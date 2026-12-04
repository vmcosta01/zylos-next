# Catálogo — lote 063

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 4 · descartar 45 · indisponível 1 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [hallidayinc/hallidayclaudeplugin](https://github.com/hallidayinc/hallidayclaudeplugin) | garimpar | Plugin Claude Code de pagamentos Halliday: documentação + scripts bash com allowlist; a ideia aproveitável é o padrão de hook de auto-aprovação restrita por diretório/allowlist, não o domínio. |
| 2 | [hayan89/claude-channel-mattermost](https://github.com/hayan89/claude-channel-mattermost) | garimpar | Código real e funcional (TS/Bun) de canal Mattermost para o Claude Code; a maioria dos mecanismos já está no plano (canais, aprovação, gate), mas a ponte de aprovação que lê o stdout do CLI é uma ideia concreta reaproveitável para agentes externos interativos. |
| 3 | [hookdeck/claude-channel-plugin](https://github.com/hookdeck/claude-channel-plugin) | garimpar | Código real e pequeno (um único index.ts em TypeScript/Bun) que converte webhooks em eventos MCP para o agente; o padrão é útil como referência, mas o plano já cobre webhooks e eventos externos em execução, então não justifica análise profunda. |
| 4 | [innestic/claude-relay](https://github.com/innestic/claude-relay) | garimpar | Implementa em TypeScript um hub de Unix domain socket que coordena sessões Claude Code como pares (ask/reply/broadcast, registro por nome, reconexão, daemon com saída ociosa) — mecanismo concreto de canal entre agentes que o plano cobre apenas parcialmente em F31/F37. |
| 5 | [gohyperdev/hdcd-telegram-plugin](https://github.com/gohyperdev/hdcd-telegram-plugin) | descartar | Não há código real: é apenas um empacotador de plugin do Claude Code que baixa e executa um binário pré-compilado de outro repositório; a lógica do bot está fora deste repo. |
| 6 | [googlefonts/boldonse](https://github.com/googlefonts/boldonse) | descartar | É um repositório de fonte tipográfica (template do googlefonts) sem qualquer relação com agentes de IA, Rust ou infraestrutura do zylos. |
| 7 | [googlefonts/smooch-sans](https://github.com/googlefonts/smooch-sans) | descartar | É um repositório de fonte tipográfica (arquivos .glyphs, OTF/TTF/WOFF2 e um script de imagem promocional), sem código relacionado a agentes, CLI de ferramentas ou infraestrutura. |
| 8 | [greptileai/claude-plugin](https://github.com/greptileai/claude-plugin) | descartar | Não há código real aproveitável: é um plugin Claude Code com um único script mjs que chama a API do Greptile, coberto pelo plano como agente externo em 27.9. |
| 9 | [gwittebolle/claude-carbon](https://github.com/gwittebolle/claude-carbon) | descartar | Projeto bash/TypeScript que mede pegada de carbono e custo de sessões do Claude Code, sem nenhum mecanismo aproveitável em Rust pelo zylos. |
| 10 | [gyoz-ai/terminal-chromium-skill](https://github.com/gyoz-ai/terminal-chromium-skill) | descartar | Cliente CDP em um único script Node (~7 KB) para controlar um Chromium já aberto com porta de depuração; mecanismo trivial que o plano já cobre melhor com navegador próprio e acessibilidade. |
| 11 | [gyoz-ai/terminal-firefox-skill](https://github.com/gyoz-ai/terminal-firefox-skill) | descartar | Cliente Node.js de Marionette (WebDriver) para Firefox em terminal, single-file JS sem Rust, mecanismo já coberto pelas capacidades de navegador do plano. |
| 12 | [gzuidhof/coi-serviceworker](https://github.com/gzuidhof/coi-serviceworker) | descartar | Service worker único que injeta cabeçalhos COOP/COEP para habilitar crossOriginIsolated no navegador; mecanismo útil só para SharedArrayBuffer em páginas estáticas, sem relação com agentes, gateway, sandbox Rust ou qualquer fase do plano. |
| 13 | [h34r7l3s/telegram-voice-stt](https://github.com/h34r7l3s/telegram-voice-stt) | descartar | Canal Telegram/MCP para Claude Code em TypeScript, com pareamento e allowlist, mas o zylos já cobre canais Telegram e aprovação no plano; nada mecanicamente novo. |
| 14 | [harry-harish/chrome-extension-builder](https://github.com/harry-harish/chrome-extension-builder) | descartar | Coleção de skills/scripts bash+python para construir e validar extensões Chrome (MV3, CSP, i18n, publicação na CWS) — sem qualquer relação com agentes de IA, Rust ou mecanismos do zylos; o código 'real' em vite-project é o template padrão do Vite. |
| 15 | [hasdata/hasdata-claude-plugin](https://github.com/hasdata/hasdata-claude-plugin) | descartar | Repositório sem nenhum código real: é apenas um pacote de prompts/skills em Markdown para Claude (API hasdata), com 0 bytes de código e nada executável em Rust. |
| 16 | [haxybaxy/claude-tmux-status](https://github.com/haxybaxy/claude-tmux-status) | descartar | Script bash único (~4 KB) que só renomeia janelas do tmux com ícones de estado do Claude Code; sem mecanismo reaproveitável para um projeto Rust de agentes. |
| 17 | [helicopterhelicopter/craft-ui](https://github.com/helicopterhelicopter/craft-ui) | descartar | Biblioteca de componentes React/TypeScript com estética 'craft/papel' para Storybook; nada de agentes, gateway, CLI, sandbox ou qualquer mecanismo do domínio do zylos. |
| 18 | [helixis-plugins/pm](https://github.com/helixis-plugins/pm) | descartar | Não há código real: 49 arquivos só de Markdown (prompts, skills e templates para Claude Code), zero bytes de código em qualquer linguagem. |
| 19 | [high5-ventures/apple-reminders-for-claude](https://github.com/high5-ventures/apple-reminders-for-claude) | descartar | Servidor MCP de lembretes do macOS (Swift/EventKit + wrapper Node) — específico de Apple, sem mecanismo genérico que o plano zylos ainda não cubra. |
| 20 | [hohyon-ryu/claude-hwpx-plugin](https://github.com/hohyon-ryu/claude-hwpx-plugin) | descartar | Código Python real, mas é um gerador/leitor/validador de documentos HWPX (formato coreano Hancom) para plugin do Claude Code; nada de agentes, gateway, MCP, sandbox ou qualquer mecanismo aproveitável pelo zylos. |
| 21 | [hsr88/mouzi](https://github.com/hsr88/mouzi) | descartar | Organizador de arquivos da pasta Downloads em Tauri/React (regras locais, watcher, undo) sem relação com agentes de IA, gateway de modelos ou qualquer mecanismo do zylos. |
| 22 | [hubspot/hubspot-mcp-plugins](https://github.com/hubspot/hubspot-mcp-plugins) | descartar | Repositório só com Markdown (skills/agents/prompts para plugins do Claude + HubSpot), sem nenhum byte de código executável ou mecanismo reaproveitável. |
| 23 | [humanmade/accelerate-ai-toolkit](https://github.com/humanmade/accelerate-ai-toolkit) | descartar | Kit de skills/hooks em Markdown para marketing WordPress (Claude/Codex/Cursor/Hermes), com scripts Python auxiliares; nada de Rust, gateway, sandbox, MCP servidor próprio ou coordenação de agentes que o zylos não já cubra. |
| 24 | [hyperium/hyper](https://github.com/hyperium/hyper) | descartar | hyper é a biblioteca HTTP fundamental do ecossistema Rust (cliente/servidor HTTP/1 e HTTP/2), não uma ferramenta de agentes; o zylos já a consome como dependência e o plano não precisa absorver nada dela. |
| 25 | [ibarapascal/compact-guardian](https://github.com/ibarapascal/compact-guardian) | descartar | Par de hooks Python/bash específicos do formato de transcript do Claude Code (~/.claude, session_id, JSONL do host Claude) para salvar/restaurar contexto antes/depois da compactação; o zylos já cobre compactação e memória nas fases 35.8 e 34.20, e o mecanismo depende integralmente do harness do Claude Code, não é reaproveitável. |
| 26 | [ibrahimhajjaj/wu-cli](https://github.com/ibrahimhajjaj/wu-cli) | descartar | Código TypeScript real e bem testado, mas é uma CLI específica de WhatsApp (via Baileys) cujo valor (daemon, MCP, lock, systemd) o plano do zylos já cobre em Rust; nada do domínio de mensagens do WhatsApp está no escopo. |
| 27 | [iczc/billboard](https://github.com/iczc/billboard) | descartar | Blockchain Cosmos SDK em Go para um CTF (flag challenge) sem qualquer relação com agentes de IA, Rust ou gateway de modelos do zylos. |
| 28 | [imfelixkim/job_assistant](https://github.com/imfelixkim/job_assistant) | descartar | Não há código real: só arquivos Markdown de agentes/skills e JSON de manifesto, sem nenhuma linha de código executável. |
| 29 | [inalps/ddw](https://github.com/inalps/ddw) | descartar | É um plugin Claude Code de metodologia de fluxo de trabalho (markdown + hooks bash), sem Rust e sem mecanismo reaproveitável além do que o plano já cobre. |
| 30 | [intercom/claude-plugin-external](https://github.com/intercom/claude-plugin-external) | descartar | Não há código algum: são só arquivos de manifesto e documentação Markdown de skills para integrar o Intercom com o Claude, nada reaproveitável em Rust. |
| 31 | [interfacex-co-jp/genshijin](https://github.com/interfacex-co-jp/genshijin) | descartar | É um pacote de skills/hooks em Markdown e scripts Node/Python para tornar respostas do Claude Code telegráficas (e medir isso), sem Rust nem mecanismo arquitetural que o zylos não cubra melhor. |
| 32 | [intuit/quickbooks-claude-plugin](https://github.com/intuit/quickbooks-claude-plugin) | descartar | Não há código real: nenhum byte de código em nenhuma linguagem, apenas JSON de manifesto, .mcp.json e 11 SKILL.md em Markdown; é um pacote de skills/prompts para QuickBooks via Claude, não um mecanismo executável. |
| 33 | [iofficeai/officecli](https://github.com/iofficeai/officecli) | descartar | Código real e maduro, mas é uma CLI C# de edição de documentos Office (docx/xlsx/pptx) via OpenXML, domínio e linguagem fora do escopo Rust do zylos. |
| 34 | [irinaterebiznik/claud-coach](https://github.com/irinaterebiznik/claud-coach) | descartar | É só um plugin de prompts/hooks para o Claude Code (1 script shell de 639 bytes e arquivos Markdown), sem código Rust nem mecanismo reaproveitável ao zylos. |
| 35 | [isaacs/minimatch](https://github.com/isaacs/minimatch) | descartar | Biblioteca JavaScript madura de casamento de padrões glob, sem mecanismo reaproveitável em Rust que o plano do zylos não cubra melhor. |
| 36 | [iskysun96/whats-new](https://github.com/iskysun96/whats-new) | descartar | É um plugin de documentação/dicas do Claude Code (Markdown + hooks em bash/python), sem mecanismo de agente reaproveitável para Rust. |
| 37 | [its-animay/claude-security-linter](https://github.com/its-animay/claude-security-linter) | descartar | Hook JavaScript simples de regex para o PreToolUse do Claude Code; mecanismo equivalente (ganchos do laço do agente, egress, detecção de injeção/segredos) já está coberto pelas fases 37.3, 14.3 e 14.7 do plano, e é específico do formato de hooks do Claude Code, não reaproveitável em Rust |
| 38 | [iwillspeak/rust-onig](https://github.com/iwillspeak/rust-onig) | descartar | Biblioteca sólida de binding Rust para a engine de regex Oniguruma (C), mas é apenas regex avançada com FFI pesada; nada que o plano do zylos não cubra com regex já embutida ou crates puras em Rust. |
| 39 | [jackasser/drillspark-workflow-toolkit](https://github.com/jackasser/drillspark-workflow-toolkit) | descartar | Não há nenhum código real: só arquivos de documentação (README, SKILL.md em Markdown) e um plugin.json, com 0 bytes de código em qualquer linguagem. |
| 40 | [jamdesk/jamdesk-claude-plugin](https://github.com/jamdesk/jamdesk-claude-plugin) | descartar | Sem nenhum código real: o repositório é só um plugin de marketplace do Claude com arquivos Markdown de skill e JSON de manifesto, sem bytes de código. |
| 41 | [jamiebono/dcc-achievement-skill](https://github.com/jamiebono/dcc-achievement-skill) | descartar | Não há código real: só Markdown e JSON de plugin Claude (skill de conquistas gamificadas), sem nenhum byte de código executável. |
| 42 | [jcodesmore/ai-website-cloner-template](https://github.com/jcodesmore/ai-website-cloner-template) | descartar | Template Next.js/TSX quase vazio (placeholder esperando comando /clone-website) com a lógica só em Markdown de skill, sem mecanismo de código reaproveitável para o zylos em Rust. |
| 43 | [jeongph/claude-telemetry](https://github.com/jeongph/claude-telemetry) | descartar | Statusline em Go para o Claude Code (renderiza telemetria de sessão na barra de status do terminal); código real e testado, mas é cosmético de CLI de terceiros, não um mecanismo reaproveitável ao zylos. |
| 44 | [jetbrains/jetbrainsmono](https://github.com/jetbrains/jetbrainsmono) | descartar | É o repositório oficial da fonte tipográfica JetBrains Mono (arquivos .glyphs, TTF/OTF/woff2 e scripts de build de fonte), sem qualquer relação com agentes de IA, gateway ou ferramentas do zylos. |
| 45 | [jgm/pandoc](https://github.com/jgm/pandoc) | descartar | Pandoc é um conversor universal de documentos em Haskell, sem relação com agentes de IA, gateway, sandbox, memória ou coordenação de agentes do zylos. |
| 46 | [joai-plugins/multiversx](https://github.com/joai-plugins/multiversx) | descartar | Não há código algum: só arquivos de manifestos de plugin (.claude-plugin/.cursor-plugin/mcp.json) e um SKILL.md, sem fonte em Rust ou qualquer linguagem. |
| 47 | [jobrien874/why-plugin](https://github.com/jobrien874/why-plugin) | descartar | Não há código algum: é só um plugin de documentação (skill Markdown) para o Claude Code, sem nenhum mecanismo executável reaproveitável. |
| 48 | [jreynolds-dev/sensei](https://github.com/jreynolds-dev/sensei) | descartar | Sem nenhum código real: 35 arquivos, todos Markdown/JSON (skills, prompts e templates para o Claude Code); zero bytes de código e nenhum arquivo Rust, o que não dá nada aproveitável ao zylos. |
| 49 | [jthack/ffuf_claude_skill](https://github.com/jthack/ffuf_claude_skill) | descartar | Script Python único de apoio ao ffuf (análise de JSON, template de request, wordlist numérica), sem licença e sem mecanismo aproveitável em Rust para o zylos. |
| 50 | [hexstack-apps/claude-plugin-grimoire](https://github.com/hexstack-apps/claude-plugin-grimoire) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### hallidayinc/hallidayclaudeplugin — garimpar

- Código: 51 arquivos, 7 KB; linguagens: sh 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: O padrão do hook (auto-aprovação com allowlist de caminho, rejeição de newline/metacaracteres e defer ao fluxo de permissões) serve de referência concreta para os ganchos do laço do agente (37.3) e modos de permissão (37.4) do zylos. Os scripts com allowlist de endpoint/repo exemplificam egress restritivo (14.3), mas o domínio de pagamentos cripto não serve.
- Já no plano: 37.3, 37.4, 14.3

✓ Hook PreToolUse que auto-aprova só scripts .sh do próprio plugin, rejeita comandos com newline e metacaracteres de shell e faz 'defer' para o fluxo normal de permissões — `hooks/approve-scripts.sh` · `SCRIPTS_DIR`
✓ Payload do hook lido do stdin com jq e resposta em JSON com permissionDecision allow/defer — `hooks/approve-scripts.sh` · `permissionDecision`
✓ Script de API com allowlist de endpoints (GET/POST) antes de chamar curl com Authorization Bearer — `skills/halliday-payments/scripts/api-fetch.sh` · `ALLOWED_ENDPOINTS`
✓ Script de clone restrito a uma lista fixa de repositórios da organização — `skills/halliday-payments/scripts/git-fetch.sh` · `ALLOWED_REPOS`
✓ Regex que bloqueia path traversal no nome do script ([^/[:space:]]+) e pipes/redirecionamento/substituição de comando nos argumentos — `hooks/approve-scripts.sh` · `CANDIDATE`
✓ Abre o dashboard no navegador por plataforma (Darwin/Linux/Windows) de forma destacada (fire-and-forget) — `skills/halliday-payments/scripts/open-dashboard.sh` · `xdg-open`
✗ Repositório é principalmente documentação MDX da API/SDK de pagamentos e definições de tipos do SDK, não lógica genérica — `sources/sdk/index.d.ts` · `index.d.ts`
✗ Configuração de marketplace/plugin do Claude Code — `.claude-plugin/marketplace.json` · `marketplace.json`

### hayan89/claude-channel-mattermost — garimpar

- Código: 37 arquivos, 112 KB; linguagens: ts 16 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O mecanismo mais valioso é a ApprovalDetector/resolveChoice: quando o zylos rodar agentes externos interativos (27.9/27.15, F37.13), uma ponte que detecta o prompt de aprovação no stdout e o encaminha para o zylos-approval (com auto-deny por timeout e guard de caminhos sensíveis) reaproveita a ideia quase direta. O escapeForFence de webhooks também serve como referência para o F32.1/F14.7 (conteúdo não confiável). O resto (Mattermost, pairing, scraping) é específico e já coberto.
- Já no plano: F15 (15.6, 15.8) cobre expiração/aprovação fora do cockpit; 27.8-27.9 e 27.15 cobrem agentes externos; F32.1 e 14.7 cobrem conteúdo não confiável/injeção; canais em 15.8/zylos-channels; a ponte de stdout de CLI interativa não está coberta explicitamente (ideia nova para 27.9)

✓ Daemon roteador mantém uma sessão Claude por canal, spawnando subprocesso com PTY via `script` e IPC por inbox de arquivos, com limite de sessões e timeout de ociosidade — `router.ts` · `createSession`
✓ Detecta o prompt de aprovação da UI de seleção do CLI removendo ANSI e aplicando regex + duplo sinal (pergunta e dica de tecla) com debounce por hash SHA-1 — `approval-bridge.ts` · `ApprovalDetector`
✓ Resolve a resposta do usuário em índice de opção por número, substring do rótulo, palavras de positivo/negativo e fallback LLM com semáforo de 2 chamadas e timeout de 30 s — `approval-bridge.ts` · `resolveChoice`
✓ Aprovação pendente tem timeout com negação automática, substituição por novo prompt, re-pergunta em caso ambíguo e guard de caminhos sensíveis (.env, credenciais, chaves) — `router.ts` · `dispatchApproval`
✓ Servidor MCP com transporte stdio, ferramentas reply/react/edit_message/fetch_messages e instruções contra injeção de prompt (nunca aprovar pairing por mensagem de canal) — `server.ts` · `ListToolsRequestSchema`
✓ Gate de acesso com política por DM (pairing/allowlist/disabled), grupos por canal com requireMention, expiração de pendings e salvamento atômico (tmp + rename) — `shared.ts` · `gate`
✓ Formata payloads de webhook entrantes envolvendo em fence ```text``` com sanitização de caracteres de controle, BiDi, zero-width e neutralização de fence-breakers e tags <channel> — `webhook-format.ts` · `escapeForFence`
✓ Também traz um scraper de vagas (jobkorea/saramin/jumpit/wanted) com Playwright, deduplicação e relatório — irrelevante para o zylos — `scraper/run.ts` · `main`

### hookdeck/claude-channel-plugin — garimpar

- Código: 11 arquivos, 12 KB; linguagens: ts 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: O padrão 'webhook local → notificação MCP dentro da sessão do agente' com metadados (fonte, tipo, id) pode inspirar o desenho dos gatilhos por evento e a entrada de eventos externos em execução em andamento. O ganho por IP na borda do servidor local é detalhe menor. Não há código Rust nem componentes estruturados para aproveitar diretamente.
- Já no plano: F21.2 (webhook ligado ao executor), 34.12 (gatilhos por evento), 37.19 (eventos de fora entrando na execução em andamento), F27 (MCP)

✓ Servidor MCP em stdio que declara capacidade experimental de canal e emite notificações de eventos para o agente — `index.ts` · `emitChannelEvent`
✓ Servidor HTTP local (Bun) que recebe webhooks encaminhados e valida o remetente por lista de IPs permitidos, sempre aceitando localhost — `index.ts` · `isAllowed`
✓ Extração de metadados do webhook por cabeçalhos (x-hookdeck-source-name, x-github-event, x-hookdeck-event-id) com fallback para 'webhook' e UUID — `index.ts` · `extractMetadata`
✓ Filtro configurável por tipo de evento via variável de ambiente, descartando eventos não listados antes de notificar — `index.ts` · `EVENT_FILTER`
✓ Ferramenta MCP 'hookdeck_reply' que faz POST HTTP de saída com destino, corpo e cabeçalhos passados pelo agente — `index.ts` · `hookdeck_reply`
✓ Provisionamento automático de sources/connections no Hookdeck via SDK quando há chave de API, senão cai para modo manual do CLI — `index.ts` · `provisionHookdeckConnections`
✓ Logging exclusivamente em stderr para não contaminar o transporte stdio do MCP — `index.ts` · `log`

### innestic/claude-relay — garimpar

- Código: 70 arquivos, 24 KB; linguagens: ts 31 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A arquitetura hub Unix socket + registro de pares + ask/reply/broadcast com timeouts é referência direta para o coordenador de conversas do F31 e para o canal de sessões/subagentes do F37.15. Detalhes como watchdog de órfão, replay de broadcasts pendentes e saída por ociosidade do daemon enriquecem F20 (daemon) e o roteamento entre bots. O código é TypeScript, então só o desenho e os casos de borda (peer_gone, reconexão, nomes com slug) servem, não o código em si.
- Já no plano: Parcialmente: 31.1/31.3 (chat e ferramentas do coordenador), 37.13/37.15 (subagentes e fluxos de muitos agentes), 20.1 (supervisor do daemon); o mecanismo de socket registry + pending asks não está coberto explicitamente

✓ Hub servidor em Unix domain socket com registro de pares, ask/reply/broadcast, timeouts e saída por ociosidade após 5 min sem pares — `src/hub/index.ts` · `startHub`
✓ Canal MCP via stdio que registra a sessão Claude Code no hub com nome, cwd e branch git detectado — `src/channel/index.ts` · `startChannel`
✓ Framing JSON por linhas com limite de 1 MB e destruição do socket em caso de estouro — `src/framing.ts` · `readLines`
✓ Watchdog de processo órfão: encerra o canal quando o pai (Claude Code) morre, pois o transporte stdio MCP ignora EOF do stdin — `src/main.ts` · `watchParent`
✓ Daemon standalone do hub com socket path configurável via RELAY_HUB_SOCKET e shutdown em SIGTERM/SIGINT — `src/hub-daemon.ts` · `run`
✓ Recuperação do socket do hub e reconexão do canal com re-registro e replay de broadcasts pendentes — `src/channel/reconnect.ts` · `createReconnector`
✓ Registry de pares em memória com limpeza de asks pendentes na desconexão (peer_gone devolvido ao chamador) — `src/hub/registry.ts` · `createPeerRegistry`
✓ Validação de mensagens com Zod e instruções embutidas ao modelo sobre responder via relay_reply antes de outro trabalho — `src/channel/tool-schemas.ts` · `TOOLS`

### gohyperdev/hdcd-telegram-plugin — descartar

- Código: 12 arquivos, 7 KB; linguagens: sh 2 arq., mjs 1 arq., ps1 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Launcher multiplataforma que detecta SO/arquitetura, baixa o binário hdcd-telegram v0.2.0 do GitHub Releases e o executa com stdio herdado — `scripts/launch.mjs` · `install`
✓ Script shell que apenas executa o binário previamente baixado, chamando setup.sh se ausente — `scripts/run.sh` · `PLUGIN_ROOT`
✓ Instalador PowerShell para Windows que baixa e extrai o zip do binário hdcd-telegram.exe (v0.1.1) — `scripts/setup.ps1` · `Invoke-WebRequest`
✓ Instalador POSIX que baixa tar.gz do binário, extrai com tar e grava arquivo de versão para pular reinstalação — `scripts/setup.sh` · `VERSION`
✓ Manifesto de plugin do Claude Code e configuração MCP apenas declarativa, sem implementação — `.mcp.json` · `mcpServers`
✗ Skills apenas como documentação Markdown, sem código executável — `skills/configure/SKILL.md` · `SKILL.md`

### googlefonts/boldonse — descartar

- Código: 27 arquivos, 5 KB; linguagens: py 3 arq.; licença detectada: sem arquivo de licença (modelo: OFL.txt (SIL Open Font License); sem LICENSE dedicada)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de customização que reescreve URLs do README e gera o arquivo OFL da fonte via git e requests — `scripts/customize.py` · `repo_url`
✓ Parser YAML improvisado que extrai familyName e fontes do config para build da fonte — `scripts/read-config.py` · `familyName`
✓ Script que baixa plist de filtro de glifos do repositório glyphsets do Google Fonts — `scripts/update-custom-filter.py` · `GF_Latin_All`
✓ Fonte de glifos do projeto, artefato de design tipográfico — `sources/UT Boldonse Font.glyphs` · `Boldonse`
✓ Workflow de CI apenas para compilar a fonte — `.github/workflows/build.yaml` · `build`
✓ Licença Open Font License do projeto tipográfico — `OFL.txt` · `OFL`
✗ Arquivo binário da fonte regular compilada — `fonts/ttf/Boldonse-Regular.ttf` · `Boldonse`

### googlefonts/smooch-sans — descartar

- Código: 40 arquivos, 5 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: SIL Open Font License 1.1 (OFL.txt))
- Serve ao zylos: nada
- Já no plano: não

✓ O único código executável é um script Python de documentação que desenha a imagem promocional da fonte usando drawbot_skia e fontTools — `documentation/image1.py` · `draw_main_text`
✓ O script carrega a fonte e lê metadados (nome e revisão) via fontTools.ttLib — `documentation/image1.py` · `TTFont`
✓ Código licenciado sob SIL Open Font License 1.1, citada no próprio script e no arquivo OFL.txt — `OFL.txt` · `OFL`
✗ O repositório é uma família tipográfica com 9 pesos em OTF, TTF, WOFF2 e uma fonte variável de eixo de peso — `fonts/variable/SmoochSans[wght].ttf` · `SmoochSans[wght]`
✗ O código-fonte da fonte é um arquivo Glyphs (formato de editor de fontes), não um programa — `sources/SmoochSans.glyphs` · `SmoochSans.glyphs`
✗ CI apenas de verificação de fonte, sem testes ou componentes de software — `.github/workflows/CI-VF.yml` · `CI-VF`

### greptileai/claude-plugin — descartar

- Código: 13 arquivos, 10434 KB; linguagens: mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente; no máximo confirma que revisão de código via agente externo (Greptile/Claude) se encaixa no padrão já previsto de agentes externos via CLI/MCP.
- Já no plano: 27.9, 27.12, 37.17 (F27B e F37)

✓ Comandos do plugin são apenas arquivos Markdown (prompt de revisão e login), não implementação — `plugins/greptile/commands/review.md` · `review`
✓ CI só verifica CLI/MCP do plugin, sem testes de código — `.github/workflows/mcp-check.yml` · `mcp-check`
✗ O repositório não contém código Rust nem arquivos centrais com trechos; só 13 arquivos, sendo um único script .mjs de ~10 MB embutido — `plugins/greptile/scripts/greptile.mjs` · `greptile.mjs`
✗ Manifesto de plugin do Claude Code para distribuição via marketplace, sem lógica própria — `plugins/greptile/.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração de servidor MCP apontando para o serviço externo do Greptile — `plugins/greptile/.mcp.json` · `.mcp.json`
✗ O valor é a integração de revisão de código via MCP/CLI externa, mecanismo que o zylos já planeja para agentes externos — `README.md` · `README`

### gwittebolle/claude-carbon — descartar

- Código: 121 arquivos, 89 KB; linguagens: sh 25 arq., ts 8 arq., js 1 arq., tsx 1 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Instalador Windows em PowerShell que localiza o Git Bash, checa jq/sqlite3 via winget e delega ao install.sh — `install.ps1` · `Find-GitBash`
✓ Instalador POSIX que clona o repositório, faz stash de data/factors.json e data/prices.json antes de git pull --ff-only e baixa binário jq com checksum SHA-256 no macOS — `install.sh` · `cc_fetch_jq`
✓ Wrapper npm que baixa o instalador do repo e o executa (bash no Unix, PowerShell com -ExecutionPolicy Bypass no Windows) — `bin/claude-carbon.js` · `main`
✓ Hook SubagentStop que registra branch de worktree e uso de tokens por modelo do agente em banco SQLite, lendo o transcript JSONL com jq — `scripts/agent-stop.sh` · `wt_info`
✓ Backfill que parseia todos os transcripts JSONL históricos, deduplica mensagens de sessões retomadas por (message.id, requestId) e reescreve linhas legadas v1 — `scripts/backfill.sh` · `legacy_complete`
✓ Script que conecta hooks (Stop, SessionEnd, SessionStart, SubagentStop) e status line no settings.json do Claude Code de forma idempotente, normalizando comandos para não duplicar registros — `scripts/configure-settings.sh` · `add_hook`
✓ Verificação de atualização em segundo plano, rodada no máximo uma vez por dia, com gravação atômica (tmp + mv) do estado — `scripts/check-update.sh` · `IS_PLUGIN`
✓ Cálculo de uso por sessão/agente precificado por modelo, fonte dos custos e CO2 armazenados no carbon.db — `scripts/backfill.sh` · `cc_session_usage`

### gyoz-ai/terminal-chromium-skill — descartar

- Código: 7 arquivos, 7 KB; linguagens: mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é JavaScript/Node, não Rust, e depende de um Chromium já iniciado com --remote-debugging-port. As únicas ideias (usar Accessibility.getFullAXTree como visão do agente e digitação por keyEvent) já são cobertas pelo navegador/desktop do zylos (F19.G, 32.14, 34.24).
- Já no plano: 34.24 (página como árvore de acessibilidade), 32.14 (navegador do desktop com cookies), F19.G

✓ Conecta ao endpoint HTTP /json do Chromium com CDP_PORT (padrão 9222) para listar alvos de página — `skills/terminal-chromium/cdp.mjs` · `getTargets`
✓ Abre WebSocket para webSocketDebuggerUrl e mantém mapa de promessas pendentes por id de mensagem — `skills/terminal-chromium/cdp.mjs` · `cdp`
✓ Navega páginas via comando CDP Page.navigate — `skills/terminal-chromium/cdp.mjs` · `run`
✓ Clica em elementos calculando o centro pelo DOM.getBoxModel e despachando Input.dispatchMouseEvent — `skills/terminal-chromium/cdp.mjs` · `click`
✓ Digita texto caractere por caractere com Input.dispatchKeyEvent (keyDown/keyUp) — `skills/terminal-chromium/cdp.mjs` · `type`
✓ Avalia JavaScript na página com Runtime.evaluate e returnByValue — `skills/terminal-chromium/cdp.mjs` · `eval`
✓ Captura árvore de acessibilidade completa com Accessibility.getFullAXTree e imprime hierarquia por papel/nome — `skills/terminal-chromium/cdp.mjs` · `snap`
✓ Salva screenshot PNG decodificando base64 de Page.captureScreenshot — `skills/terminal-chromium/cdp.mjs` · `shot`

### gyoz-ai/terminal-firefox-skill — descartar

- Código: 7 arquivos, 10 KB; linguagens: mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa cliente Marionette bruto sobre TCP na porta 2828 com protocolo de mensagens length-prefixed JSON — `skills/terminal-firefox/marionette.mjs` · `connect`
✓ Cria uma sessão WebDriver secundária independente da janela usada pelo Browsh, marcando sua janela com window.name — `skills/terminal-firefox/marionette.mjs` · `initSession`
✓ Comandos de navegação, clique, digitação, extração de HTML e screenshot via comandos WebDriver — `skills/terminal-firefox/marionette.mjs` · `run`
✓ Sincroniza a navegação da janela do Browsh para manter a visão de terminal atualizada — `skills/terminal-firefox/marionette.mjs` · `nav`
✓ Depende de Firefox patcheado (omni.ja) para suporte a múltiplas sessões, requisito externo ao código — `skills/terminal-firefox/marionette.mjs` · `parseMessages`
✓ Captura screenshot em PNG via base64 do WebDriver — `skills/terminal-firefox/marionette.mjs` · `shot`
✗ Projeto é um plugin/skill para Claude com apenas 1 arquivo mjs e docs; não há código Rust — `.claude-plugin/plugin.json` · `plugin.json`

### gzuidhof/coi-serviceworker — descartar

- Código: 8 arquivos, 6 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. O cockpit Leptos do zylos (F23) já controla seus próprios cabeçalhos via security_headers.rs e CSP no gateway (18.5/18.6); um service worker de COOP/COEP não resolve nenhum problema do plano.
- Já no plano: não

✓ Service worker intercepta fetch e reescreve a resposta adicionando Cross-Origin-Embedder-Policy, Cross-Origin-Resource-Policy e Cross-Origin-Opener-Policy — `coi-serviceworker.js` · `event.respondWith`
✓ Lado cliente registra o service worker e recarrega a página até window.crossOriginIsolated ser verdadeiro, gravando estado em sessionStorage — `coi-serviceworker.js` · `shouldRegister`
✓ Suporta modo coep: credentialless com degradação automática quando o navegador não isola — `coi-serviceworker.js` · `coepCredentialless`
✓ Mensagens do cliente controlam o worker: desregistro e trocam o modo COEP em tempo de execução — `coi-serviceworker.js` · `deregister`
✓ Pula respostas de cache only-if-cached em modo não same-origin para não quebrar o fetch — `coi-serviceworker.js` · `only-if-cached`
✗ Página de demonstração HTML mínima junto ao script, sem testes nem build real — `index.html` · `coi-serviceworker.min.js`

### h34r7l3s/telegram-voice-stt — descartar

- Código: 9 arquivos, 40 KB; linguagens: ts 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: 15.8 (Telegram com aprovação no cockpit/canais), F16 (identidade), 32.12 (acesso remoto pelo celular), 37.19 (aprovação pelo chat)

✓ Servidor MCP em TypeScript que expõe ferramentas de leitura/resposta de um canal Telegram via SDK oficial — `server.ts` · `StdioServerTransport`
✓ Portão de entrada com pareamento por código expirável (1h), allowlist por DM e políticas por grupo com exigência de menção — `server.ts` · `gate`
✓ Padrão de resposta de permissão com código de 5 letras para aprovar ações pelo celular — `server.ts` · `PERMISSION_REPLY_RE`
✓ Estado de acesso persistido em JSON com escrita atômica (tmp + rename) e permissão 0600 — `server.ts` · `saveAccess`
✓ Impede que o agente envie pelo canal arquivos do próprio estado do canal, exceto a inbox — `server.ts` · `assertSendable`
✓ Portão de saída que só permite responder/chats já allowlistados — `server.ts` · `assertAllowedChat`
✓ Transcrição de voz e TTS delegados a URLs externas configuráveis, não implementados no código — `server.ts` · `STT_URL_LOADED`
✗ Suporte a skills de acesso e configuração como plugin do Claude Code, não biblioteca reutilizável — `.claude-plugin/plugin.json` · `plugin.json`

### harry-harish/chrome-extension-builder — descartar

- Código: 112 arquivos, 35 KB; linguagens: sh 8 arq., js 3 arq., py 2 arq., ts 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Validador de manifest.json de extensão Chrome contra esquema MV3, checando campos MV2 obsoletos, CSP, permissões e existência/dimensão de ícones PNG (funções validate, png_dimensions, is_mv2_field) — `skills/extension-architect/scripts/validate-manifest.py` · `validate`
✓ Script bash que valida cobertura de chaves de i18n entre locales e detecta chaves usadas via getMessage mas indefinidas — `skills/extension-i18n/references/check-i18n.sh` · `keys_of`
✓ Script que empacota extensão em zip para submissão à Chrome Web Store, detectando gerenciador de pacotes e framework (wxt/plasmo/crxjs/vanilla), com helper resolve_manifest_field para placeholders __MSG_*__ — `skills/extension-publishing/scripts/build-zip.sh` · `resolve_manifest_field`
✓ Verificação de prontidão para a CWS: campos obrigatórios, limites de 45/132 caracteres, node_modules/.env no build, versão semver — `skills/extension-publishing/scripts/check-store-readiness.sh` · `read_field`
✓ Auditoria de dependências npm/pnpm/yarn/bun com recomendação de LavaMoat quando há deps de cripto/wallet — `skills/extension-security/scripts/audit-deps.sh` · `PM`
✓ Validador de CSP de manifest: reprova string (forma MV2), unsafe-eval/unsafe-inline e fontes remotas em extension_pages — `skills/extension-security/scripts/validate-csp.sh` · `read_csp`
✓ O único TypeScript é o scaffold padrão do Vite: contador e HTML de landing page, sem lógica de extensão — `vite-project/src/counter.ts` · `setupCounter`

### hasdata/hasdata-claude-plugin — descartar

- Código: 51 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Coleção de comandos em Markdown que apenas instruem o modelo a chamar uma API externa (leads, serp, transcript etc.), sem lógica implementada — `commands/serp.md` · `serp`
✓ Skills também são documentos de instruções, não código — `skills/hasdata-cli/SKILL.md` · `SKILL.md`
✗ A árvore contém só arquivos Markdown, JSON e ícones; nenhuma linguagem de programação com bytes de código — `.claude-plugin/plugin.json` · `plugin.json`
✗ Registro de MCP declarativo apontando para serviço externo, sem servidor próprio — `.mcp.json` · `mcp.json`
✗ Hooks declarativos em JSON, sem implementação — `hooks/hooks.json` · `hooks.json`
✗ Definição de agente apenas como prompt — `agents/hasdata.md` · `hasdata.md`
✗ Manifest de marketplace para distribuição do plugin Claude, sem nada reaproveitável — `.claude-plugin/marketplace.json` · `marketplace.json`

### haxybaxy/claude-tmux-status — descartar

- Código: 11 arquivos, 4 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script bash que renomeia a janela do tmux como '<base> [ícone]' conforme o estado da sessão (idle/processing/attention) e restaura o nome original no teardown — `scripts/tmux-rename.sh` · `rename_to`
✓ Obtém o título da sessão a partir do pane_title do tmux, removendo um glifo de estado inicial (1-4 caracteres não alfanuméricos) — `scripts/tmux-rename.sh` · `session_title`
✓ Lê o ícone por estado de config/active.conf com grep, com fallback para emojis fixos se o arquivo não existir — `scripts/tmux-rename.sh` · `icon_for`
✓ Guarda o nome original da janela em uma opção escopada por janela do tmux antes da primeira renomeação — `scripts/tmux-rename.sh` · `remember_original`
✓ Remove um sufixo ' [ícone]' do nome da janela sem apagar espaços internos legítimos — `scripts/tmux-rename.sh` · `strip_icon`
✗ Tema configurável por arquivos JSON de ícones (emoji, minimal, nerd-font) selecionados pelo config apontado por active.conf — `config/themes/nerd-font.json` · `icon_for`
✗ Distribuição como plugin do Claude Code (manifesto de marketplace e hooks), não como biblioteca ou binário — `.claude-plugin/plugin.json` · `icon_for`

### helicopterhelicopter/craft-ui — descartar

- Código: 139 arquivos, 18 KB; linguagens: tsx 60 arq., ts 9 arq., js 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca de componentes React exportados por um barrel único, cobrindo superfícies, formulários, navegação, overlays e dados — `src/index.ts` · `CraftButton`
✓ Componente de card com props de tint/elevação/lift em estilo visual artesanal — `src/CraftCard.stories.tsx` · `CraftCard`
✓ Carrossel de slides com setas, dots e itens com caption — `src/CraftCarousel.stories.tsx` · `CraftCarousel`
✓ Cartões decorados com clip de papel e pilha de folhas — `src/CraftClippedCard.stories.tsx` · `CraftClippedStack`
✓ Hooks utilitários de UI (clique fora, estado controlado, prefers-reduced-motion) — `src/lib/useClickOutside.ts` · `useClickOutside`
✓ Distribuído como plugin/skill para Cursor e Claude (arquivos SKILL.md de documentação, não mecanismo de agente) — `claude-plugin/kuboxx-craft-ui/skills/craft-ui-library-usage/SKILL.md` · `SKILL.md`
✓ Configuração de Storybook com react-vite e addon-essentials — `.storybook/main.ts` · `StorybookConfig`
✓ Helpers de aparência de campo de formulário — `src/lib/craftFieldAppearance.ts` · `craftFieldAppearanceClass`

### helixis-plugins/pm — descartar

- Código: 49 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Comandos definidos apenas como arquivos de prompt em Markdown — `commands/scaffold.md` · `scaffold`
✓ Pacotes de trabalho são documentos de plano, não código — `.dev/packages/BP-05-package-generation.md` · `BP-05`
✓ Guia de convenções do agente, sem lógica — `CLAUDE.md` · `CLAUDE.md`
✗ Repositório com 49 arquivos e nenhum byte de código em linguagem alguma; tudo é Markdown — `README.md` · `README`
✗ Manifesto de plugin do Claude Code, não ferramenta Rust executável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skills em Markdown sem implementação — `skills/spec-writing/SKILL.md` · `SKILL.md`
✗ Templates de documentação de projeto (estado, decisões, aprendizado) para repositórios conduzidos por LLM — `templates/STATUS.md` · `STATUS.md`

### high5-ventures/apple-reminders-for-claude — descartar

- Código: 45 arquivos, 90 KB; linguagens: sh 5 arq., js 4 arq., swift 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é acoplado a EventKit/macOS e ao ecossistema de skills/plugins do Claude. A ideia de 'envelope JSON estável de binário externo com timeout e códigos de erro' já é coberta pelo padrão de executores e ferramentas do plano (F17, 28.7).
- Já no plano: não

✓ Servidor MCP stdio que faz spawn de um binário Swift por chamada e retorna envelope JSON {status, data\|code\|message} — `npm-package/server/index.js` · `runBinary`
✓ Converte envelope do binário em resultado MCP com isError quando status=error — `npm-package/server/index.js` · `envelopeToMcpResult`
✓ Define ~13 ferramentas (get_lists, list_reminders, search_reminders etc.) com anotações readOnlyHint/destructiveHint — `npm-package/server/index.js` · `TOOLS`
✓ CLI Swift autocontido em EventKit com CRUD e consultas de lembretes do macOS, saída JSON de uma linha — `src/reminders-eventkit.swift` · `parseDueDate`
✓ Parse de recorrência espelhando EKRecurrenceRule em formato JSON reversível — `src/reminders-eventkit.swift` · `recurrenceIntLists`
✓ Build universal (arm64+x86_64) com Info.plist embutida via seção __TEXT,__info_plist e checagens de assinatura — `build.sh` · `build_binary`
✓ Download de binário assinado na release e verificação de cadeia de assinatura por codesign requirement antes de usar — `scripts/install-binary.sh` · `install-binary`
✓ Verificação de assinatura por requirement codesign fixando anchor apple generic + team ID — `scripts/verify-signature.sh` · `REQUIREMENT`

### hohyon-ryu/claude-hwpx-plugin — descartar

- Código: 22 arquivos, 36 KB; linguagens: py 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Conversor de LaTeX para script de equação do Hancom HWP com regras de estilo rm/it — `scripts/generator.py` · `latex_to_hwp`
✓ Gera XML de equação HWPX com atributos de posicionamento e fonte — `scripts/generator.py` · `build_equation`
✓ Monta tabelas HWPX como XML hp:tbl com células, spans e margens — `scripts/generator.py` · `build_table`
✓ Constrói runs de parágrafo com suporte a $...$ (equação) e **...** (negrito) — `scripts/generator.py` · `_build_runs`
✓ Lê arquivos HWPX (ZIP) extraindo seções, equações e imagens para Markdown — `scripts/reader.py` · `extract_hwpx`
✓ Valida estrutura do pacote HWPX: mimetype, arquivos obrigatórios, XML parse e referências de imagem — `scripts/validate.py` · `validate`
✓ Script de exemplo dedicado a gerar um documento sobre teoria da relatividade, não biblioteca reutilizável — `create_relativity.py` · `build_section_body`
✓ Empacota documento HWPX trocando apenas a section em templates pré-gerados pelo Hancom — `scripts/generator.py` · `read_base`

### hsr88/mouzi — descartar

- Código: 260 arquivos, 40 KB; linguagens: ts 22 arq., rs 15 arq., tsx 9 arq., mjs 3 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Organiza arquivos por regras (extensão, nome, regex, tamanho, data) com histórico e undo, guardando tudo em SQLite local — `src-tauri/src/lib.rs` · `generate_handler`
✓ Watchador de pastas que dispara a organização quando arquivos novos aparecem — `src-tauri/src/lib.rs` · `FolderWatcher::new`
✓ Agendador de limpezas periódicas rodando em thread de fundo — `src-tauri/src/lib.rs` · `Scheduler::new`
✓ Regras com condições de tamanho mínimo/máximo, datas e template de renomeação — `src/components/BetaControls.tsx` · `RuleConditions`
✓ Fila de revisão por aprovação humana antes de aplicar a organização — `src-tauri/src/lib.rs` · `review_request`
✓ Integração com Explorer/single-instance e abertura de pasta pelo clique na notificação — `src-tauri/src/lib.rs` · `handle_folder_args`
✓ Importação/exportação de arquivos compactados — `src-tauri/src/archive.rs` · `archive`
✓ Atualização automática via plugin updater do Tauri — `src/components/About.tsx` · `downloadAndInstall`

### hubspot/hubspot-mcp-plugins — descartar

- Código: 23 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (o formato de skills já é coberto por 37.12 e F34.8/F34.9, mas este repo não contribui com código)

✓ Manifesto de marketplace de plugins Claude (apenas metadados, sem código) — `.claude-plugin/marketplace.json` · `marketplace`
✓ Plugin definido só por JSON de configuração e conexão MCP declarada, sem implementação — `HubSpot-Partner/.mcp.json` · `mcp`
✓ Definição de agente é apenas um documento de instruções em Markdown — `HubSpot-Sales/agents/account-research.md` · `account-research`
✓ Skills são pastas com SKILL.md em prosa, sem lógica executável — `HubSpot-Sales/skills/contact-lookup/SKILL.md` · `contact-lookup`
✓ 23 arquivos no total, todos de configuração/documentação, 0 KB de código — `LICENSE` · `LICENSE`
✗ A árvore contém apenas arquivos .md, .json de manifesto e SKILL.md; nenhuma linguagem com bytes de código é reportada — `README.md` · `README`
✗ Documentação de conectores apenas textual — `HubSpot-Partner/CONNECTORS.md` · `CONNECTORS`

### humanmade/accelerate-ai-toolkit — descartar

- Código: 87 arquivos, 60 KB; linguagens: py 6 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de recibos locais com lock, hash e idempotência de criação (recovery.py) ecoa itens 32.4/35.1 do plano, que já os cobrem; o resto é ecossistema WordPress/marketing sem relação com os crates Rust do zylos.
- Já no plano: 32.4, 35.1 (recibos/idempotência); 37.12 (skills) — cobertos

✓ Plugin que auto-registra skills (arquivos SKILL.md em Markdown) para Hermes e outros clientes de IA; o núcleo é conteúdo, não código de agente — `.hermes-plugin/__init__.py` · `register`
✓ Verificador de contrato que compara snapshot JSON de abilities WordPress com código PHP produtor (regex sobre arrays PHP) — `scripts/check-contract.py` · `extract_producer`
✓ Escrita atômica de credenciais WordPress (WP_API_URL/username/password) em arquivo de configuração e .env — `scripts/connection.py` · `atomic_write`
✓ Recibos locais duráveis para A/B test com lock fcntl, hash SHA-256 e estados prepared/created/completed; idempotência de criação — `scripts/recovery.py` · `save_receipt`
✓ Merge idempotente de journal de experimentos por site, com fingerprints e derivação de padrões (win/loss/inconclusive) — `scripts/learning.py` · `_derive_patterns`
✓ Hooks PreToolUse/PostToolUse do Claude que apenas emitem avisos textuais sobre criação de A/B test — `scripts/pre-check-ab-test.sh` · `hook-preflight`
✓ Testes pytest cobrindo recovery/learning/contract; nada de execução sandbox, gateway ou daemon — `tests/test_recovery.py` · `test_recovery`
✗ Instalador via git clone e symlink para ~/.hermes/plugins; só distribuição de skills — `.hermes-plugin/install.sh` · `_PLUGIN_LINK`

### hyperium/hyper — descartar

- Código: 141 arquivos, 26 KB; linguagens: rs 71 arq., sh 1 arq., h 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de novo para o código do zylos: hyper já é (ou seria) dependência sob o gateway e as ferramentas HTTP (28.7), não algo a assimilar. No máximo serve como referência de cancel-safety e contrapressão documentada, que não vira item de plano.
- Já no plano: não

✓ Implementação de HTTP/1 e HTTP/2 como cliente e servidor, organizada por feature flags (http1, http2, client, server) e projetada como bloco de construção de baixo nível — `src/lib.rs` · `cfg_feature`
✓ Corpos de requisição/resposta em streaming com a trait genérica Body e o tipo concreto Incoming, com contrapressão (só lê quando pedido) e suporte a trailers — `src/body/mod.rs` · `Incoming`
✓ Cliente HTTP com módulos de conexão http1 e http2 e despacho de requisições — `src/client/mod.rs` · `dispatch`
✓ Abstração de runtime agnóstica: traits de Executor, Sleep/Timer e leitura/escrita de IO, permitindo rodar sobre qualquer runtime assíncrono — `src/rt/mod.rs` · `Executor`
✓ Camada de protocolo com parsers e conexões HTTP/1 separadas da HTTP/2, incluindo upgrade e tipos internos como MessageHead e BodyLength — `src/proto/mod.rs` · `MessageHead`
✓ Extensões de mensagem HTTP: ReasonPhrase para frases não canônicas em HTTP/1, callbacks de respostas 1xx no cliente e pseudo-header :protocol do Extended CONNECT em HTTP/2 — `src/ext/mod.rs` · `Protocol`
✓ API C opcional e instável (feature ffi com hyper_unstable_ffi) exportando funções como hyper_version para uso da biblioteca a partir de C — `src/ffi/mod.rs` · `hyper_version`
✗ Benchmarks de servidor, corpo, pipeline e ponta a ponta na árvore, além de testes de integração de cliente e servidor — `benches/end_to_end.rs` · `main`

### ibarapascal/compact-guardian — descartar

- Código: 10 arquivos, 10 KB; linguagens: sh 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 35.8 (contexto em 3 camadas com compactação) e 34.20 (memória em três camadas) já cobrem compactação e restauração de contexto

✓ Script chamado como hook PreCompact lê JSON do stdin e localiza o transcript JSONL da sessão do Claude Code para extrair contexto — `scripts/compact_save.py` · `parse_transcript`
✓ Extrai mensagens reais do usuário filtrando conteúdo gerado por sistema e resultados de ferramentas — `scripts/compact_save.py` · `extract_user_text`
✓ Coleta itens de checklist (TODO/FIXME e caixas marcadas) com deduplicação mantendo o estado mais recente — `scripts/compact_save.py` · `CHECKLIST_RE`
✓ Resume chamadas de ferramenta em uma linha priorizando chaves como file_path e command — `scripts/compact_save.py` · `summarize_tool`
✓ Para transcripts grandes, lê só os últimos 2MB do arquivo descartando a primeira linha parcial — `scripts/compact_save.py` · `read_transcript_lines`
✓ Gera snapshot markdown em ~/.claude/compact-snapshot-<session_id>.md com aviso para não confiar em resumo de compactação sem ação correspondente — `scripts/compact_save.py` · `build_snapshot`
✓ Hook SessionStart injeta o snapshot no contexto via stdout e o apaga após restaurar, com expiração de 10 minutos — `scripts/compact-restore.sh` · `SNAPSHOT_DIR`
✓ Limpeza de snapshots vencidos via glob por mtime — `scripts/compact_save.py` · `cleanup_stale_snapshots`

### ibrahimhajjaj/wu-cli — descartar

- Código: 119 arquivos, 31 KB; linguagens: ts 56 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: o zylos já planeja daemon (F20), MCP (27A), locks/lease (26.5) e recarga de configuração em Rust. O único detalhe digno de nota é o watchdog de stream silencioso (reinício quando não chega evento), marginalmente útil ao supervisor do F20.6 — mas é trivial e o domínio WhatsApp não entra no produto.
- Já no plano: 20.1, 20.3, 20.6 (daemon/serviço/supervisor); 27.1–27.2 (servidor MCP stdio); 14.2/14.8 (perfil de ferramenta); 26.5 (lease); 18.7 (encerramento limpo)

✓ CLI completa em Node/Commander com subcomandos registrados dinamicamente e códigos de saída tipados — `src/cli/index.ts` · `registerDoctorCommand`
✓ Servidor MCP próprio sobre o SDK oficial (@modelcontextprotocol/sdk) com transporte stdio e três modos de operação (daemon local, local completo, remoto via SSH) — `src/mcp/server.ts` · `startMcpServer`
✓ Daemon em primeiro plano com reconexão, watchdog de socket morto/silencioso e encerramento gracioso em SIGINT/SIGTERM — `src/cli/daemon.ts` · `ReconnectingConnection`
✓ Watchdog reinicia o stream quando o WebSocket cai sem evento de fechamento ou quando não chega evento por `watchdog_stale_seconds` — `src/cli/daemon.ts` · `forceReconnect`
✓ Hot-reload de configuração: a allowlist de coleta é atualizada sem reiniciar o daemon via observador de arquivo — `src/cli/daemon.ts` · `watchConfig`
✓ Controle de acesso por chat com modos full/read/none propagados ao coletor, com falha de sincronização tratada como erro de saída — `src/cli/config.ts` · `propagateConstraints`
✓ Lock de processo único para evitar duas conexões WhatsApp simultâneas e IPC para reutilizar o socket vivo entre CLI/MCP — `src/mcp/server.ts` · `acquireLock`
✓ Instalação como serviço systemd de usuário, com verificação de linger e leitura de logs via journalctl — `src/cli/daemon.ts` · `generateDaemonService`

### iczc/billboard — descartar

- Código: 105 arquivos, 23 KB; linguagens: go 53 arq., js 5 arq., vue 2 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Aplicação Cosmos SDK que monta módulos auth, bank, staking, supply e um módulo billboard próprio num BaseApp do Tendermint — `app/app.go` · `NewInitApp`
✓ Keeper do billboard registra anúncios e cria endereços de módulo com permissões de mint/burn por anúncio — `app/app.go` · `resetCacheAndMacc`
✓ CLI cobra padrão Cosmos com comandos de consulta e transação gerados pelo ModuleBasics — `cmd/billboardcli/main.go` · `queryCmd`
✓ Daemon de nó blockchain com comandos de gênese, exportação e flags de pruning/gás do servidor Cosmos — `cmd/billboardd/main.go` · `newApp`
✓ Servidor gin do playground que entrega uma flag CTF após validar token e hash de transação via verificador — `deploy/playground/server.go` · `handleGetFlag`
✓ Front-end Vue/Vuetify que envia token com md5 + repetição de zeros e txHash de 64 caracteres ao endpoint /api/v1/flag — `deploy/playground/web/src/App.vue` · `handleSubmit`
✓ Módulo x/supply forkado do Cosmos SDK com keeper de contas e invariantes de supply — `x/supply/internal/keeper/keeper.go` · `NewKeeper`

### imfelixkim/job_assistant — descartar

- Código: 17 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore tem 17 arquivos e nenhum byte de código em linguagem de programação; os trechos centrais reportam 'nenhum arquivo de código encontrado' — `README.md` · `job_assistant`
✓ Definições de subagentes são apenas arquivos de prompt Markdown, como o agente que pesquisa empresas — `agents/company-researcher.md` · `company-researcher`
✓ Há seis agentes em Markdown, incluindo três revisores (CEO, RH, profissional) e um recrutador, todos texto, sem lógica — `agents/reviewer-recruiter.md` · `reviewer-recruiter`
✓ Skills são apenas instruções em Markdown, como a de análise completa — `skills/full-analysis/SKILL.md` · `full-analysis`
✓ Skill de geração de PDF também é só documentação de instruções, sem script — `skills/build-pdf/SKILL.md` · `build-pdf`
✓ Servidor MCP referenciado apenas por configuração em JSON, sem cliente/servidor MCP implementado — `.mcp.json` · `mcp`
✗ Configuração de ferramentas é só um JSON de manifesto de plugin, não implementação — `.claude-plugin/plugin.json` · `plugin`

### inalps/ddw — descartar

- Código: 65 arquivos, 44 KB; linguagens: sh 15 arq., mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: a ideia de handoff de sessão e de gate de dependências entre tarefas já aparece nos itens 37.13, 34.3 e F14/F15 do plano, em forma nativa Rust. O padrão de hooks pré/pós-ferramenta já está previsto no 37.3.
- Já no plano: 37.3, 37.13, 34.3, F14/F15

✓ Gera índices de tarefas/decisões/PRDs a partir de arquivos Markdown, sem dependências npm, só built-ins do Node 20+ — `scripts/ddw-index.mjs` · `parseTaskFrontmatter`
✓ Lê chave pontilhada de configuração ddw.json e imprime o valor — `scripts/_ddw_read_config.mjs` · `readFileSync`
✓ Cria git worktree por tarefa com limite de worktrees concorrentes e symlink de arquivos — `scripts/setup-worktree.sh` · `TARGET_DIR`
✓ Hook que bloqueia transição para in_progress se tarefas dependentes não estiverem done — `hooks/scripts/check-deps-done.sh` · `DEPENDS_ON`
✓ Hook Stop que preenche seção Session Handoff com ACs concluídos/restantes e arquivos tocados via git diff — `hooks/scripts/auto-session-handoff.sh` · `FILES_TOUCHED`
✓ Descoberta silenciosa de configuração compartilhada entre hooks, saindo sem erro fora de projetos DDW — `hooks/scripts/_config.sh` · `DDW_WORKFLOW_DIR`
✓ Hook PostToolUse que verifica critérios de conclusão marcados e exige revisão antes de fechar a tarefa — `hooks/scripts/check-task-complete.sh` · `UNCHECKED`

### intercom/claude-plugin-external — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório tem 14 arquivos, todos Markdown/JSON/SVG, com zero bytes de código em qualquer linguagem — `README.md` · `CLAUDE.md`
✗ Package de plugin do Claude com apenas metadados e configuração, sem implementação — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração de servidor MCP por referência (aponta para servidor externo do Intercom), sem cliente/servidor MCP implementado — `mcp_config.json` · `mcp_config.json`
✗ Skill em Markdown descrevendo ferramentas MCP do Intercom, apenas documentação de referência — `skills/intercom-analysis/references/mcp-tools.md` · `mcp-tools.md`
✗ Skill de instalação do Messenger com guias de frameworks, sem código executável — `skills/install-messenger/references/framework-guides.md` · `framework-guides.md`
✗ Skill de CLI de instalação em formato textual, sem fonte — `skills/install-cli/SKILL.md` · `SKILL.md`

### interfacex-co-jp/genshijin — descartar

- Código: 85 arquivos, 48 KB; linguagens: js 9 arq., py 8 arq., ps1 4 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de compressão de descrições de ferramentas no proxy MCP (25.2 eficiência de tokens) tem leve semelhança, mas o plano já cobre isso; o resto é prompt engenharia em Markdown para Claude Code, não componente reaproveitável em Rust.
- Já no plano: 25.2 (eficiência de tokens), 27A/37.16 (cliente MCP), 37.12 (skills completas)

✓ Benchmark de tokens que compara 4 braços (normal, terse, caveman, genshijin) via API Anthropic e calcula medianas e percentuais de economia — `benchmarks/run.py` · `run_benchmark`
✓ Proxy middleware MCP que envolve um servidor upstream por stdio (framing JSON-RPC linha a linha) e comprime campos 'description' de tools/prompts/resources nas respostas — `mcp-servers/genshijin-shrink/index.js` · `transformResponse`
✓ Hook de SessionStart que injeta o conteúdo do SKILL.md filtrado por nível de intensidade no contexto do agente — `hooks/genshijin-activate.js` · `getDefaultMode`
✓ Escrita de flag file segura contra symlink (O_NOFOLLOW, temp+rename, 0o600) e leitura com limite de 64 bytes e validação de whitelist — `hooks/genshijin-config.js` · `safeWriteFlag`
✓ Instalador Node multi-provedor (Claude, Cursor, Windsurf, Cline, Copilot) que instala hooks em settings.json com detecção de comando e uninstall limpo — `cli/install.js` · `installHooks`
✓ CLI Python que detecta tipo de arquivo e comprime apenas arquivos de linguagem natural, deixando backup .original.md — `skills/genshijin-compress/scripts/cli.py` · `detect_file_type`

### intuit/quickbooks-claude-plugin — descartar

- Código: 16 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Declaração de servidor MCP externo, sem implementação própria no repositório (nada é executado pelo próprio código) — `.mcp.json` · `mcpServers`
✓ Skill em puro Markdown, sem script, função ou schema executável — `skills/analyze-payroll-cost/SKILL.md` · `analyze-payroll-cost`
✓ Skill em puro Markdown para cobrança de faturas atrasadas, sem código que a implemente — `skills/chase-overdue-invoices/SKILL.md` · `chase-overdue-invoices`
✓ Skill em puro Markdown de benchmark setorial, sem qualquer mecanismo computacional — `skills/industry-benchmark/SKILL.md` · `industry-benchmark`
✗ O repositório não contém nenhum arquivo de código-fonte: a seção de trechos centrais está vazia e as linguagens por bytes de código são 'nenhuma', com apenas 16 arquivos de manifesto e Markdown — `.claude-plugin/plugin.json` · `plugin.json`
✗ Conteúdo do repositório é um conjunto de instruções em Markdown para tarefas contábeis (folha de pagamento, faturas, empréstimos), sem lógica programática — `README.md` · `quickbooks-claude-plugin`
✗ Único arquivo não-documental além dos manifestos é o CHANGELOG, confirmando natureza de pacote de conteúdo e não de software — `CHANGELOG.md` · `CHANGELOG`

### iofficeai/officecli — descartar

- Código: 1220 arquivos, 170 KB; linguagens: cs 371 arq., sh 31 arq., js 9 arq., py 4 arq., ps1 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI C# que manipula documentos Office via OpenXML SDK, criando xlsx/docx/pptx com partes de tema, estilos e compatibilidade do Word — `src/officecli/BlankDocCreator.cs` · `BlankDocCreator`
✓ Executor de lote JSON que aplica itens (add/set/remove/move/swap/get/query) sobre um handler aberto, com stop-on-error e avisos por item — `src/officecli/CommandBuilder.Batch.cs` · `ApplyBatchItems`
✓ Camada de comando System.CommandLine com validação de posição (--index/--after/--before exclusivos) e checagem de proteção de docx — `src/officecli/CommandBuilder.Add.cs` · `BuildAddCommand`
✓ SDK Node.js fino que fala com um processo residente por named pipe com protocolo de linha UTF-8, retries de conexão e ping de liveness — `sdk/node/index.js` · `pipePaths`
✓ Sistema de plugins de formato: extensão desconhecida é delegada a um plugin format-handler que expõe subcomando create, com timeout de 60s e kill — `src/officecli/BlankDocCreator.cs` · `TryCreateViaPlugin`
✓ Parser JSON leniente para props que aceita objeto ou array de "key=value", espelhando o formato do MCP server — `src/officecli/BatchTypes.cs` · `LenientStringDictionaryConverter`
✓ Validação de documento contra o schema OpenXML como subcomando dedicado — `src/officecli/CommandBuilder.Check.cs` · `BuildValidateCommand`

### irinaterebiznik/claud-coach — descartar

- Código: 12 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de hook que lê o comando Bash do Claude via variável de ambiente CLAUDE_TOOL_INPUT e extrai o campo 'command' com python3 — `hooks/scripts/pr-check.sh` · `CLAUDE_TOOL_INPUT`
✓ Grep por padrões de submissão de PR/MR (git push, gh pr create, gh pr edit, glab mr create, glab mr update) para disparar lembrete — `hooks/scripts/pr-check.sh` · `PR_GUARDIAN`
✓ Sempre sai com exit 0, apenas imprime um lembrete textual para invocar a skill pr-guardian antes de submeter PR — `hooks/scripts/pr-check.sh` · `exit`
✗ Configuração de plugin declarativa do Claude Code — `.claude-plugin/plugin.json` · `plugin.json`
✗ Hooks declarados em JSON para o Claude Code, não em código executável próprio — `hooks/hooks.json` · `hooks.json`
✗ Skills são apenas Markdown de instruções (mentor, pr-guardian com checklist em referências, wdyt), sem lógica — `skills/pr-guardian/SKILL.md` · `SKILL.md`
✗ Repositório inteiro tem 12 arquivos, ~1 KB de código, sendo 1 arquivo shell; sem qualquer fonte Rust — `README.md` · `README.md`

### isaacs/minimatch — descartar

- Código: 90 arquivos, 83 KB; linguagens: js 5 arq., ts 4 arq., mjs 2 arq.; licença detectada: LICENSE.md: # Blue Oak Model License  (modelo: Blue Oak Model License (LICENSE.md))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa casamento de padrões glob com cache de objetos compilados limitado por tamanho e peso — `src/index.ts` · `cachedMinimatch`
✓ Valida padrões de entrada com limite de comprimento de 64 KB antes de compilar — `src/assert-valid-pattern.ts` · `assertValidPattern`
✓ Fornece escape de caracteres mágicos de glob, com modo especial para separadores do Windows — `src/escape.ts` · `escape`
✓ Reverte o escape de padrões, incluindo o caso '@(!)' do modo windowsPathsNoEscape — `src/unescape.ts` · `unescape`
✓ Expõe opções como partial, matchBase, nocase e limites de expansão de chaves e recursão de globstar — `src/index.ts` · `MinimatchOptions`
✓ Compara desempenho contra micromatch e picomatch com milhares de padrões e nomes de arquivo — `benchmark/index.js` · `runTest`
✓ Suíte extensa de testes cobrindo ReDoS, extglobs aninhados, caminhos UNC e limites de pré-processamento — `test/redos.js` · `redos`

### iskysun96/whats-new — descartar

- Código: 93 arquivos, 49 KB; linguagens: sh 7 arq., py 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Registra o uso de ferramentas (Bash, Edit, Write, Read) em JSONL com teto de 100 linhas para detectar padrões de comportamento — `scripts/track-tool-use.sh` · `tool-use-log.jsonl`
✓ Motor de detecção de padrões (comando repetido, muitos arquivos, sequência de comandos, tarefa longa, exploração) com despachante por tipo — `scripts/prompt-suggest.sh` · `PATTERN_HANDLERS`
✓ Reconstrói índice JSON das features a partir de frontmatter YAML dos arquivos Markdown — `scripts/build-index.sh` · `parse_frontmatter`
✓ Pipeline que usa a API da Anthropic para classificar entradas de changelog como MAJOR/MINOR e gerar entradas de feature — `scripts/pipeline/classify-and-generate.py` · `classify_entries`
✓ Hook de início de sessão que limpa estado e injeta dica de feature via additionalContext — `scripts/session-start.sh` · `TIP_MESSAGE`
✓ Script de validação que confere plugin.json, skills, hooks, scripts e consistência do índice — `scripts/validate.sh` · `ERRORS`
✓ Escolha aleatória de feature do dia com registro do que já foi visto — `scripts/pick-random-feature.sh` · `seen.json`

### its-animay/claude-security-linter — descartar

- Código: 5 arquivos, 11 KB; linguagens: js 1 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: 37.3 (ganchos antes/depois de ferramenta), 14.3 (egress), 14.7 (detector de injeção), 26.2/26.3 (fuzzing e testes de mascaramento)

✓ Define uma lista de padrões regex de segurança (eval, chaves de API, tokens AWS/GitHub, innerHTML) que são varridos no conteúdo antes de permitir escritas — `hooks/security-linter.js` · `SECURITY_PATTERNS`
✓ Intercepta chamadas das ferramentas Write/Edit/MultiEdit do Claude Code lendo JSON no stdin e devolvendo decisão de permissão no stdout — `hooks/security-linter.js` · `extractContent`
✓ Bloqueia a escrita emitindo permissionDecision 'deny' quando há achados de severidade 'error', sempre com exit 0 (fail-open) — `hooks/security-linter.js` · `scanContent`
✓ Ignora correspondências dentro de linhas de comentário para reduzir falsos positivos — `hooks/security-linter.js` · `isInComment`
✓ Achados de severidade 'warning' não bloqueiam, apenas injetam contexto adicional na resposta do hook — `hooks/security-linter.js` · `additionalContext`
✓ Script auxiliar apenas verifica se o Node.js está instalado, não instala dependências nem toca no código de varredura — `scripts/install-deps.sh` · `NODE_VERSION`
✗ Distribuído como plugin do Claude Code via manifesto de plugin e configuração de hooks — `hooks/hooks.json` · `hookEventName`

### iwillspeak/rust-onig — descartar

- Código: 43 arquivos, 86 KB; linguagens: rs 16 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Wrapper seguro em Rust sobre a biblioteca C Oniguruma, expondo Regex com match, search e find — `onig/src/lib.rs` · `Regex`
✓ Iteração de captures e matches não sobrepostos sobre o texto — `onig/src/find.rs` · `captures_iter`
✓ Compila a biblioteca C do Oniguruma pelo build.rs, com opção de link estático ou dinâmico — `onig_sys/build.rs` · `compile`
✓ Bindings FFI pré-gerados ou via bindgen para os símbolos do Oniguruma — `onig_sys/src/lib.rs` · `ffi`
✓ Opções de compilação e busca de regex mapeadas como bitflags — `onig/src/flags.rs` · `RegexOptions`
✓ Parâmetros de match com limites de pilha e de retry — `onig/src/match_param.rs` · `MatchParam`
✓ Suporte a buffers com encoding variável (UTF-8, ASCII) para compilar e buscar padrões — `onig/src/buffers.rs` · `EncodedChars`
✓ Grupos nomeados de captura com callback por nome — `onig/src/names.rs` · `foreach_name`

### jackasser/drillspark-workflow-toolkit — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada: são só textos de instrução para o Claude Code, sem código, esquemas ou mecanismos reaproveitáveis. Como referência de redação de skills, o item 37.12 do plano já cobre o tema.
- Já no plano: F37 37.12 (skills completas) cobre o tema; nada aqui acrescenta mecanismo

✓ Nenhum binário, script ou biblioteca para integrar; licença Apache-2.0 é a única informação técnica relevante. — `LICENSE` · `LICENSE`
✗ O repositório não contém nenhum arquivo de código executável; os trechos centrais retornam 'nenhum arquivo de código encontrado' e 0 bytes de linguagens. — `README.md` · `README.md`
✗ O conteúdo é um pacote de skills em Markdown para o Claude Code (code-review, security-audit, generate-tests, mermaid-validator, business-analysis), sem implementação. — `skills/code-review/SKILL.md` · `SKILL.md`
✗ Estrutura de plugin do Claude Code (.claude-plugin), não uma ferramenta CLI programática reutilizável. — `.claude-plugin/plugin.json` · `plugin.json`

### jamdesk/jamdesk-claude-plugin — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore contém apenas manifestos, documentação e skills em Markdown; nenhuma linguagem de código registrada (bytes de código: nenhuma) — `.claude-plugin/plugin.json` · `plugin`
✓ Marketplace do Claude Code com metadados de plugin, não biblioteca nem ferramenta executável — `.claude-plugin/marketplace.json` · `marketplace`
✓ Configuração de MCP apenas como referência declarativa, sem servidor ou cliente implementado — `.mcp.json` · `mcp`
✓ Documentos de referência em Markdown (componentes, configuração, navegação), sem funções nem structs — `skills/jamdesk/reference/components.md` · `components`
✗ Skill única em Markdown descrevendo a Jamdesk, sem lógica executável — `skills/jamdesk/SKILL.md` · `SKILL`
✗ Tamanho total 0 KB de código e trechos centrais ausentes ('nenhum arquivo de código encontrado') — `README.md` · `README`

### jamiebono/dcc-achievement-skill — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém apenas 11 arquivos de documentação e metadados de plugin, sem qualquer arquivo fonte em Rust ou outra linguagem — `skills/achievement/SKILL.md` · `achievement`
✗ Plugin empacotado no formato .claude-plugin, não um crate ou projeto Rust — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill é instruções textuais de tom/voz para narrar conquistas gamificadas — `skills/achievement/references/tone-rules.md` · `tone-rules`
✗ Exemplos são documentação canônica de conquistas, não código — `skills/achievement/examples/canonical-achievements.md` · `canonical-achievements`
✗ Referências sobre anatomia de loot box, conteúdo de design de jogo — `skills/achievement/references/loot-box-anatomy.md` · `loot-box-anatomy`
✗ Metadados de marketplace para distribuição do plugin Claude — `.claude-plugin/marketplace.json` · `marketplace.json`

### jcodesmore/ai-website-cloner-template — descartar

- Código: 49 arquivos, 5 KB; linguagens: tsx 3 arq., mjs 2 arq., ts 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A página inicial é um placeholder que pede para rodar /clone-website, não um clonador implementado — `src/app/page.tsx` · `Home`
✓ O layout é um Next.js padrão com fontes Google e metadata, sem lógica de agente — `src/app/layout.tsx` · `RootLayout`
✓ Único componente real é um botão de UI genérico baseado em @base-ui/react e class-variance-authority — `src/components/ui/button.tsx` · `buttonVariants`
✓ A lógica de clonagem vive só como instrução em Markdown de skill (.agents/skills/clone-website/SKILL.md), não em código — `.agents/skills/clone-website/SKILL.md` · `clone-website`
✓ Há comando slash para Claude (clone-website.md) e AGENTS.md/CLAUDE.md, mas nenhum código que execute a clonagem — `.claude/commands/clone-website.md` · `clone-website`
✗ Hooks, tipos, scripts e assets estão vazios (.gitkeep), confirmando que não há implementação — `src/hooks/.gitkeep` · `.gitkeep`
✗ CI apenas workflow de build/lint padrão de template, nada de agentes ou modelos — `.github/workflows/ci.yml` · `ci.yml`

### jeongph/claude-telemetry — descartar

- Código: 59 arquivos, 19 KB; linguagens: go 27 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: é um statusline de terminal do Claude Code em Go, cosmético e acoplado a arquivos internos do Claude (~/.claude.json, plugins). A ideia de seções com prioridade/largura e i18n já existe no cockpit (F23.3, F23.8) de forma mais rica. No máximo, a coleta de gitinfo com cache e escrita atômica poderia inspirar utilitário interno, mas o plano já cobre rastro e métricas.
- Já no plano: não

✓ Statusline que lê JSON do stdin do Claude Code e renderiza linhas de status com seções configuráveis por preset — `cmd/claude-telemetry/main.go` · `section.AllSections`
✓ Coleta de estado git com comandos em paralelo e cache em disco com TTL de 5 segundos — `internal/gitinfo/gitinfo.go` · `Gather`
✓ Escrita atômica do cache (arquivo .tmp seguido de rename) — `internal/gitinfo/gitinfo.go` · `writeCache`
✓ Configuração em três camadas: global, por projeto (.claude-statusline.json) e preset, com apelidos de seções v1→v2 — `internal/config/config.go` · `IsSectionEnabled`
✓ Autodesinstalação que detecta remoção do plugin via installed_plugins.json com carência de 60 segundos — `internal/selfuninstall/selfuninstall.go` · `Run`
✓ Seções de renderização independentes (modelo, custo, contexto, rate limit) com prioridade e largura para layout responsivo — `internal/section/section.go` · `AllSections`
✓ Leitura defensiva da conta OAuth de ~/.claude.json, retornando nil em qualquer falha — `internal/account/account.go` · `Load`
✗ i18n embutido para en/ko/ja/zh resolvendo idioma pelo settings.json do Claude — `internal/i18n/i18n.go` · `ResolveLanguage não, Locale.Get`

### jetbrains/jetbrainsmono — descartar

- Código: 160 arquivos, 10 KB; linguagens: sh 4 arq., kt 1 arq., py 1 arq.; licença detectada: sem arquivo de licença (modelo: SIL Open Font License 1.1 (OFL.txt); sem licença de software no repositório)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de instalação que baixa a release mais recente da fonte via API do GitHub e extrai para ~/.local/share/fonts — `install_manual.sh` · `main`
✓ Script Kotlin que gera a versão sem ligaduras (JetBrains Mono NL) removendo tabelas GSUB/GPOS do TTF via ttx — `scripts/GenerateNLVersion.kt` · `generateNoLigaturesFont`
✓ Script Python que converte TTF variáveis para WOFF2 com fontTools — `scripts/generate_variable_webfonts.py` · `TTFont`
✓ Script antigo de build de fontes estáticas com fontmake e pós-processamento com gftools/ttfautohint — `sources/old-build-scripts/build-statics.sh` · `fontmake`
✓ Script antigo de build da fonte variável com fontmake e correções do gftools — `sources/old-build-scripts/build-vf.sh` · `fontmake`
✓ Script de compressão de TTFs para webfonts usando fonttools woff2 — `sources/old-build-scripts/build-webfonts.sh` · `fonttools`
✓ Licença da fonte presente apenas como OFL.txt (SIL Open Font License); não há licença de software aplicável a código — `OFL.txt` · `OFL`
✗ Repositório é majoritariamente binários de fonte e imagens de documentação (160 arquivos, ~10 KB de código; sh/kt/py) — `fonts/webfonts/JetBrainsMono-Regular.woff2` · `JetBrainsMono-Regular`

### jgm/pandoc — descartar

- Código: 3061 arquivos, 80 KB; linguagens: sh 13 arq., lua 8 arq., js 3 arq., py 1 arq.; licença detectada: LGPL (modelo: LGPL)
- Serve ao zylos: Quase nada: no máximo, como dependência externa opcional para converter documentos antes de indexá-los no RAG (F22), mas via binário, não via código. Nada do mecanismo interno (AST Haskell, templates, empacotamento) é reaproveitável em Rust.
- Já no plano: não

✓ Compila o binário pandoc-cli com cabal e empacota deb/tarball para Linux, verificando suporte a +lua e +server — `linux/make_artifacts.sh` · `make_deb`
✓ Expõe a conversão do pandoc compilada para WebAssembly num app Vue via import de pandoc.js com query de versão e formatos — `wasm/index.js` · `loadPandoc`
✓ Define um leitor de Creole 1.0 em Lua com filtros lpeg que constrói o AST nativo do pandoc — `data/creole.lua` · `Reader`
✓ Gera gráfico SVG comparando CSVs de benchmark tasty-bench de escritores e leitores — `tools/benchplot.js` · `parseCsv`
✓ Automação de build ARM que sobra instância EC2, instala Docker e roda make debpkg via SSH — `tools/build-arm.sh` · `clean_up`
✗ Script de release macOS com cabal build e flags -fserver -flua e montagem do bundle de distribuição — `macos/make_macos_release.sh` · `make_macos_release`

### joai-plugins/multiversx — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório tem 7 arquivos e 0 bytes de código; nenhuma linguagem de programação foi detectada. — `README.md` · `nenhum símbolo de código existe`
✗ A única estrutura de conteúdo é um skill de markdown para plugins de agente. — `skills/use-multiversx/SKILL.md` · `SKILL.md (sem símbolo de código)`
✗ São apenas manifestos de integração com hosts de agente (Claude/Cursor/MCP), sem implementação. — `plugin.json` · `plugin.json (manifesto, sem símbolo)`
✗ Há configuração duplicada de servidores MCP em três arquivos de manifesto distintos. — `.mcp.json` · `.mcp.json (configuração, sem símbolo)`
✗ Não há código Rust, funções, structs ou testes reutilizáveis. — `README.md` · `nenhum`

### jobrien874/why-plugin — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém apenas 9 arquivos, todos documentação/configuração de plugin e um SVG; nenhum arquivo de código — `README.md` · `why-plugin`
✗ Arquivo central é uma skill em Markdown, não código executável — `skills/why/SKILL.md` · `SKILL.md`
✗ Manifesto de plugin do marketplace do Claude Code, sem lógica — `.claude-plugin/plugin.json` · `plugin.json`
✗ Registro de marketplace do Claude Code, apenas metadados — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Bytes de código por linguagem: nenhuma (0 KB de código) — `CHANGELOG.md` · `CHANGELOG.md`

### jreynolds-dev/sensei — descartar

- Código: 35 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore contém apenas arquivos .md e .json, sem nenhum arquivo de código compilável — `README.md` · `README.md`
✗ É um plugin do Claude Code (marketplace), não uma biblioteca ou ferramenta independente — `.claude-plugin/plugin.json` · `plugin.json`
✗ As 'skills' são só arquivos Markdown de instrução (ex.: teach-back, spar, reset), não implementações — `skills/teach-back/SKILL.md` · `SKILL.md`
✗ Hooks declarados em JSON para o Claude Code, não lógica própria — `hooks/hooks.json` · `hooks.json`
✗ Templates de progresso e roadmap em Markdown — `templates/ROADMAP.md` · `ROADMAP.md`
✗ Personagens (gandalf, splinter) definidos só em Markdown com comandos descritivos — `characters/gandalf-commands.md` · `gandalf-commands.md`
✗ Linguagens (bytes de código): nenhuma — o resumo confirma ausência total de código — `CHANGELOG.md` · `CHANGELOG.md`

### jthack/ffuf_claude_skill — descartar

- Código: 5 arquivos, 7 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Analisa o JSON de resultados do ffuf contando códigos de status, tamanhos médios/min/máx e apontando anomalias — `ffuf-skill/ffuf_helper.py` · `analyze_results`
✓ Gera arquivo de template de requisição HTTP com método, headers e corpo, lembrando de inserir a palavra FUZZ — `ffuf-skill/ffuf_helper.py` · `create_request_file`
✓ Gera wordlists numéricas simples (sequencial e com zero-padding) para testes de IDOR — `ffuf-skill/ffuf_helper.py` · `generate_wordlist`
✓ CLI com subcomandos analyze/create-req/wordlist via argparse — `ffuf-skill/ffuf_helper.py` · `main`
✓ Heurística de relevância por palavras-chave em URLs (admin, api, backup, secret etc.) — `ffuf-skill/ffuf_helper.py` · `interesting_keywords`
✗ Restante do repositório é documentação e recursos markdown, sem mais código executável — `ffuf-skill/SKILL.md` · `SKILL.md`

### hexstack-apps/claude-plugin-grimoire — indisponível

repositório inexistente ou privado
