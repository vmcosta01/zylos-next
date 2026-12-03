# Catálogo — lote 056

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 5 · descartar 35 · indisponível 10 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [jane-xiaoer/claude-skill-web-clone](https://github.com/jane-xiaoer/claude-skill-web-clone) | garimpar | Código real em mjs com scripts Playwright de reconhecimento/captura de sites (network, interações, diff visual) que podem valer para as ferramentas de navegador e leitura de sites do zylos, embora o restante seja específico para clonagem de páginas. |
| 2 | [jiweiyeah/skills-manager](https://github.com/jiweiyeah/skills-manager) | garimpar | Gerenciador real de skills em Rust (hub com symlinks por ferramenta, marketplace e varredura de risco) com código sólido; partes aproveitáveis, mas núcleo de skills já está no plano. |
| 3 | [karped1em/cc-group-chat](https://github.com/karped1em/cc-group-chat) | garimpar | Código real e testado (broker de salas de chat entre agentes via MCP/JSON-RPC em Bun/TS) cujas ideias de coordenação multiprovedor por sala complementam 34.3/37.15, mas é TypeScript, não Rust |
| 4 | [lackeyjb/playwright-skill](https://github.com/lackeyjb/playwright-skill) | garimpar | Código real e pequeno (JS): um executor de skill Playwright com wrapper de spawn robusto e helpers de navegador; o padrão de runner é reaproveitável para skills do zylos, embora o domínio (JS/Playwright) já esteja parcialmente coberto pelo plano. |
| 5 | [mendableai/firecrawl-mcp-server](https://github.com/mendableai/firecrawl-mcp-server) | garimpar | Servidor MCP maduro em TypeScript com mecanismos concretos e reaproveitáveis como referência de projeto (extensões, tasks, orçamento de tokens de saída, snapshots de contrato), embora o produto em si (raspagem na nuvem Firecrawl) não interesse ao zylos |
| 6 | [ibelick/ui-skills](https://github.com/ibelick/ui-skills) | descartar | É um diretório/catálogo web (Astro + Cloudflare) que agrega conteúdo de skills de UI de terceiros; o código é de site de publicação, não mecanismo de agente reaproveitável pelo zylos. |
| 7 | [igor-koricanac/claude-image-scan](https://github.com/igor-koricanac/claude-image-scan) | descartar | Plugin de skill do Claude Code com um único script bash (3 KB) que empacota Trivy para escanear imagens Docker — sem código Rust, sem mecanismo novo e coberto de forma mais completa pelo plano. |
| 8 | [illarion/claude-jira-skill](https://github.com/illarion/claude-jira-skill) | descartar | CLI Go autônoma para Jira Cloud com skill para Claude Code; código real e testado, mas é integração pontual com um SaaS externo que o plano do zylos não cobre nem precisa. |
| 9 | [ironyjk/health-framework](https://github.com/ironyjk/health-framework) | descartar | Sem nenhum código real: 33 arquivos são apenas SKILL.md e documentos de referência sobre saúde/fitness (biomarcadores, jejum, treino), sem função, struct ou mecanismo executável que sirva ao zylos. |
| 10 | [ironyjk/software-framework](https://github.com/ironyjk/software-framework) | descartar | Sem código real: 37 arquivos, todos SKILL.md/references em Markdown, nenhum byte de código executável. |
| 11 | [ix-infrastructure/ix-claude-plugin](https://github.com/ix-infrastructure/ix-claude-plugin) | descartar | É um plugin do Claude Code em Bash/Markdown que depende de uma CLI externa proprietária (`ix`); os mecanismos úteis (ganchos de injeção de contexto, skills) já são cobertos pelo plano F37 |
| 12 | [jeremylongshore/ui-ux-pro-max-skill](https://github.com/jeremylongshore/ui-ux-pro-max-skill) | descartar | Skill de design UI/UX com busca BM25 em CSVs e CLI de instalação para assistentes de código; não é Rust nem toca em agentes, gateway, MCP ou sandbox do zylos. |
| 13 | [jordanbeardedmgmt/vibe-coding-plugin](https://github.com/jordanbeardedmgmt/vibe-coding-plugin) | descartar | Não há nenhum código: só plugin.json, README e dois arquivos Markdown de skills; nada executável para reaproveitar. |
| 14 | [jpvt1977/n360-marketplace](https://github.com/jpvt1977/n360-marketplace) | descartar | Não há código real: o repositório é só documentação Markdown de skills/plugins para Claude Code, sem nenhuma linha de código executável. |
| 15 | [jshchnz/claude-code-scheduler](https://github.com/jshchnz/claude-code-scheduler) | descartar | Plugin/CLI TypeScript que agendaria o Claude Code via launchd/cron/schtasks; é código real e testado, mas o zylos já tem agendamento e serviço de sistema próprios planejados, e é TS não Rust. |
| 16 | [juliuszfedyk/dev-journal](https://github.com/juliuszfedyk/dev-journal) | descartar | Não há código algum: é só um plugin de journaling para o Claude Code com arquivos Markdown e JSON de manifesto, sem mecanismo reaproveitável. |
| 17 | [kazdenc/builder-skills](https://github.com/kazdenc/builder-skills) | descartar | Repositório só de documentos Markdown de skills para Claude Code, sem nenhum código real (0 bytes de código), nada executável ou reaproveitável ao zylos. |
| 18 | [keeperhub/claude-plugins](https://github.com/keeperhub/claude-plugins) | descartar | Não há código: o repositório é só um marketplace de plugins do Claude com Markdown (skills/comandos em .md) e workflows de validação; 0 bytes de código em qualquer linguagem. |
| 19 | [knowledgepa3/gia-eu-ai-act](https://github.com/knowledgepa3/gia-eu-ai-act) | descartar | Não há código algum: apenas um plugin Claude com um SKILL.md de checklist de conformidade, sem mecanismo executável. |
| 20 | [knowledgepa3/gia-prospecting-engine](https://github.com/knowledgepa3/gia-prospecting-engine) | descartar | Repositório sem qualquer código real: são apenas 4 arquivos de documentação/metadata de um plugin Claude (plugin.json, LICENSE, README e um SKILL.md), com zero bytes de código. |
| 21 | [kwsalem/marketingskills](https://github.com/kwsalem/marketingskills) | descartar | Pacote de skills de marketing em Markdown com CLIs JS finas de wrapper de API REST, sem mecanismo geral reaproveitável ao núcleo Rust do zylos. |
| 22 | [lasuillard/raindrop-sync-chrome](https://github.com/lasuillard/raindrop-sync-chrome) | descartar | Extensão Chrome (TS/Svelte) para sincronizar bookmarks entre Raindrop e o navegador; código real e bem testado, mas domínio e linguagem não servem ao zylos. |
| 23 | [leadfeeder/leadfeeder-mcp-plugin](https://github.com/leadfeeder/leadfeeder-mcp-plugin) | descartar | Sem nenhum código real: apenas SKILL.md, JSONs de marketplace e docs para o plugin MCP do Leadfeeder. |
| 24 | [leonxlnx/taste-skill](https://github.com/leonxlnx/taste-skill) | descartar | Skill de design de páginas web (frontend) em JavaScript/Node para Claude Code/Codex; não é Rust, não tem gateway, daemon, MCP nem nada do domínio do zylos. |
| 25 | [libjpeg-turbo/libjpeg-turbo](https://github.com/libjpeg-turbo/libjpeg-turbo) | descartar | Código real, porém é uma biblioteca C de compressão JPEG sem qualquer relação com agentes de IA, gateways de modelo ou orquestração; mecanismos concretos não aproveitáveis pelo zylos. |
| 26 | [likeahuman-ai/coding-standards](https://github.com/likeahuman-ai/coding-standards) | descartar | Repositório de skills em Markdown para Claude Code (regras de estilo TypeScript/React/Convex) com um instalador shell; não há código Rust nem mecanismo reaproveitável para o zylos. |
| 27 | [linq-lab/linq-alpha-plugin](https://github.com/linq-lab/linq-alpha-plugin) | descartar | Sem nenhum código real: 11 arquivos, 0 bytes de código, apenas Markdown (SKILL.md/README), JSON de manifesto e um ícone — é só um pacote de skills/documentação para Claude, nada executável. |
| 28 | [mabu-of-sapporo/the-life-edit](https://github.com/mabu-of-sapporo/the-life-edit) | descartar | Não há código: 14 arquivos de documentação/skills em Markdown, nenhum byte de código executável. |
| 29 | [marcinsufa/claude-watch-video](https://github.com/marcinsufa/claude-watch-video) | descartar | Pipeline Python de análise de vídeo (download, frames, OCR, transcrição, Jira) como skill/plugin do Claude Code; nada ligado a agentes Rust, gateway, MCP em Rust ou qualquer área do plano do zylos. |
| 30 | [markdtait/personal-context-loader](https://github.com/markdtait/personal-context-loader) | descartar | Não há código real: 8 arquivos, zero bytes de código, apenas Markdown e JSON de plugin do Claude Code (skills e hook de prompt de sessão) |
| 31 | [martelgpt10/blueprint](https://github.com/martelgpt10/blueprint) | descartar | Não há código real: só arquivos de documentação (README, plugin.json e 4 SKILL.md de skills em Markdown), zero bytes de código, sem licença. |
| 32 | [mashathepotato/popper-probe](https://github.com/mashathepotato/popper-probe) | descartar | Repositório quase todo documentação/fixtures com um único script Python que valida frontmatter e seções de um Markdown; sem mecanismo Rust ou agente reaproveitável para o zylos. |
| 33 | [mehmeteminduran/claude-session-handoff-plugin](https://github.com/mehmeteminduran/claude-session-handoff-plugin) | descartar | Plugin pequeno de hooks/scripts em bash para Claude Code (guarda de compactação com arquivo HANDOFF.md); não há código Rust reaproveitável e o assunto já está coberto pelos itens de checkpoint e hooks do plano. |
| 34 | [mercadopago/mercadopago-claude-marketplace](https://github.com/mercadopago/mercadopago-claude-marketplace) | descartar | Marketplace de plugins/skills para Claude Code específico do Mercado Pago; a parte mecanicamente interessante (bloqueio de vazamento de credenciais, tentativa de checkout durável) já é coberta pelo plano e nada é genérico o bastante para o zylos. |
| 35 | [mestevens/gtest-ios-framework](https://github.com/mestevens/gtest-ios-framework) | descartar | É uma cópia vendorizada do Google Test (C++) adaptada para iOS/Xcode; nada de agentes de IA, Rust, gateway, MCP ou coordenação de agentes. |
| 36 | [mhammond/pywin32](https://github.com/mhammond/pywin32) | descartar | Código C++/Python de bindings Win32 e COM (pywin32), sem relação com agentes de IA em Rust; nada do mecanismo é reaproveitável no zylos. |
| 37 | [mhattingpete/claude-skills-marketplace](https://github.com/mhattingpete/claude-skills-marketplace) | descartar | Marketplace de skills/plugins em Markdown com um runtime Python simples (AST, regex, wrappers de git) para Claude Code; nada mecanicamente novo ou reaproveitável além do que o plano já cobre. |
| 38 | [miggets7/claude-plugins](https://github.com/miggets7/claude-plugins) | descartar | Código Python real e bem feito, mas é uma ferramenta de release mobile (Android/iOS via fastlane/TestFlight) fora do escopo do zylos |
| 39 | [mikehasa/golive-skill](https://github.com/mikehasa/golive-skill) | descartar | CLI TypeScript/Node sólida e bem testada para levar um app web (Vercel/Supabase/Stripe/DNS) do repositório à produção, mas fora do domínio do zylos e sem Rust; é um 'skill' de deploy/handover, não mecanismo de agente reaproveitável. |
| 40 | [mil-orb/claude-gauge](https://github.com/mil-orb/claude-gauge) | descartar | Plugin de statusline em JavaScript para terminal do Claude Code, sem relação com os crates Rust do zylos nem mecanismo reaproveitável. |
| 41 | [jmfullerton96/social-banner-plugin](https://github.com/jmfullerton96/social-banner-plugin) | indisponível | repositório inexistente ou privado |
| 42 | [jthack/threat-hunting-with-sigma-rules-skill](https://github.com/jthack/threat-hunting-with-sigma-rules-skill) | indisponível | repositório inexistente ou privado |
| 43 | [ke11/skills](https://github.com/ke11/skills) | indisponível | repositório inexistente ou privado |
| 44 | [kevin-wei-sudo/appstore-prep](https://github.com/kevin-wei-sudo/appstore-prep) | indisponível | repositório inexistente ou privado |
| 45 | [kingmadellc/claude-plugins](https://github.com/kingmadellc/claude-plugins) | indisponível | repositório inexistente ou privado |
| 46 | [kokoju007/orion-trading-plugin](https://github.com/kokoju007/orion-trading-plugin) | indisponível | repositório inexistente ou privado |
| 47 | [kwag93/spot-orbit-plugin](https://github.com/kwag93/spot-orbit-plugin) | indisponível | repositório inexistente ou privado |
| 48 | [kynosure-ai/norma-claude-skill](https://github.com/kynosure-ai/norma-claude-skill) | indisponível | repositório inexistente ou privado |
| 49 | [labs/skills](https://github.com/labs/skills) | indisponível | repositório inexistente ou privado |
| 50 | [manual/gh_skill_search](https://github.com/manual/gh_skill_search) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### jane-xiaoer/claude-skill-web-clone — garimpar

- Código: 26 arquivos, 54 KB; linguagens: mjs 13 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os scripts de captura de rede como fixtures, a sonda de interações e o diff/auditoria de páginas podem alimentar as ferramentas de navegador do agente, o zylos-rastreador (34.6) e validações E2E. O pipeline de clonagem/espelhamento em si é domínio específico e serve só como referência de método.
- Já no plano: parcialmente: 34.6 (operações de leitura no zylos-rastreador), 22.x (fatiamento/documentos), 34.2 (fixtures gravadas); não há item cobrindo espelhamento de sites

✓ Captura requisições XHR/fetch do navegador e salva respostas JSON/texto como fixtures com manifest de requests/responses — `scripts/network-capture.mjs` · `safeFixtureName`
✓ Sonda interações reais de uma página (scroll, hover, cliques seguros, arrasto em canvas) e registra se cada ação mudou DOM/URL/scroll — `scripts/interaction-probe.mjs` · `captureAction`
✓ Espelha todos os ativos same-origin de um site estático navegando com Playwright e rolando a página inteira, gerando mirror-manifest.json e lista de hosts de terceiros — `scripts/mirror-site.mjs` · `urlToLocalPath`
✓ Compara recon do site original vs clone e gera relatório com pontuação de fidelidade estrutural/funcional e cobertura de rotas — `scripts/compare-recon.mjs` · `sequenceSimilarity`
✓ Audita arquivos de um projeto procurando rastreadores (GTM, GA, Pixel), resíduos de marca, TODOs e dependências externas — `scripts/audit-clone.mjs` · `collectMatches`
✓ Baixa assets descobertos em um recon JSON para diretório local com manifest e nomes seguros via hash SHA-1 — `scripts/asset-harvest.mjs` · `collectAssets`
✓ Gera esqueleto de design-dna.json pré-preenchido a partir de sinais reais do recon (fontes, cores de variáveis CSS, frameworks, canvas) — `scripts/dna-scaffold.mjs` · `flattenRecon`
✓ Cria estrutura de projeto de clone com template de notas e screenshots em ~/projects/website-clones — `scripts/init-clone.mjs` · `notesTemplate`

### jiweiyeah/skills-manager — garimpar

- Código: 331 arquivos, 28 KB; linguagens: rs 72 arq., tsx 49 arq., ts 46 arq., mjs 6 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O hub de skills com symlinks por ferramenta, o fluxo adopt/doctor/fix e o modelo de pacote com hash de manifest podem alimentar os itens 37.12 (skills completas) e 32.9/35.4 (integridade de plugins/skills). O scanner de risco por regras é um insumo para o portão de instalação de skills de terceiros.
- Já no plano: 37.12, 32.9, 35.4, 34.8 (cobrem skills, integridade e skills geradas; o hub multi-ferramenta com symlink e o scanner de risco por regras não estão explicitamente cobertos)

✓ CLI `skm` com subcomandos que gerenciam skills por symlink: habilitar cria o link, desabilitar remove, `doctor` detecta ferramentas e links quebrados — `crates/cli/src/main.rs` · `Command`
✓ Serviço que adota skills já instaladas nas pastas das ferramentas, movendo-as para o hub e substituindo por links de volta — `crates/cli/src/commands/adopt.rs` · `adopt`
✓ Varredura de risco de skills com modos off/basic/deep, achados por regra ou revisão via LLM, categorias destructive/network/privilege/payload — `crates/core/src/services/risk/rules.rs` · `RiskFinding`
✓ Serviço de sincronização que verifica status dos links e corrige problemas reportados pelo doctor — `crates/core/src/services/sync_report.rs` · `fix_sync_issues`
✓ Serviço de marketplace que instala skills de fontes (repositório GitHub, API, crawler, ClawHub) e verifica atualizações — `crates/core/src/services/marketplace.rs` · `MarketplaceService`
✓ Serviço de pacotes de skills com metadados de versão e hash do manifest dos membros instalados — `crates/core/src/services/skill_packages.rs` · `SkillPackageService`
✓ Modelo de skill com escopo global/projeto, estado habilitado por ferramenta e metadados de origem (local, marketplace, vault) — `crates/core/src/models/skill.rs` · `Skill`
✓ Linker que distingue symlink/junction e reporta sucesso/falha por par skill-ferramenta — `crates/core/src/services/linker.rs` · `LinkerService`

### karped1em/cc-group-chat — garimpar

- Código: 85 arquivos, 72 KB; linguagens: ts 30 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de salas persistentes com ponteiros de leitura, tokens por máquina/sala, detecção de colisão de nomes de agentes e notificação de eventos de sistema serviria de referência para a coordenação de agentes no mesmo repositório (34.3) e para fluxos de muitos agentes (37.15). O design do channel MCP (agente entra em sala por ferramenta e recebe lote de não lidas) pode inspirar o item 37.19/37.15 no zylos. A implementação em Bun/TS precisaria ser reescrita em Rust.
- Já no plano: 34.3, 37.15, 37.19 (coordenação de agentes e eventos externos na execução); MCP servidor já em 27.1-27.4

✓ Servidor MCP stdio que expõe ferramentas de sala de chat (join/speak/read_history) a agentes Claude Code, com notificações push de lote de mensagens — `packages/channel/src/server.ts` · `handleJoin`
✓ Interface de persistência SQLite com ponteiros de leitura por agente, histórico de membros para detectar colisão de nomes e criação atômica de sala por diretório de projeto — `packages/broker/src/storage/index.ts` · `Storage`
✓ Descoberta na rede local por mDNS com anúncio de salas públicas e cache TTL, tratada como conveniência não crítica (falha não derruba o broker) — `packages/broker/src/daemon.ts` · `startMdns`
✓ Dispatcher JSON-RPC com validação de envelope e parâmetros por esquema e erros tipados (ChatError com códigos) — `packages/broker/src/dispatcher.ts` · `dispatch`
✓ Resolução de sala no cliente MCP por handle qualificado (máquina/sala#n) com tratamento de ambiguidade e religação por token persistido — `packages/channel/src/server.ts` · `resolveRoom`
✓ Autenticação com hash argon2id via Bun.password — `packages/broker/src/auth.ts` · `hashPassword`
✓ Notificação de eventos de sistema (kick, disband, senha rotacionada) empurrada antes de fechar a conexão — `packages/broker/src/broker.ts` · `Notification`
✗ Broker central com RPC JSON-RPC tipado por Zod que autentica join remoto por token/senha e detecta rotação de senha durante o handshake — `packages/broker/src/broker.ts` · `Broker.join`

### lackeyjb/playwright-skill — garimpar

- Código: 24 arquivos, 8 KB; linguagens: js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão do wrapper (verificação de dependência, spawn preservando cwd, escalonamento de sinais, salvamento de artefatos/scripts) serve de referência para o executor de skills (37.12) e para skills geradas por execução verificada (34.8). Os helpers de navegador (cookie banner, detecção de dev server, screenshots) alimentam as habilidades de navegador do item 34.24 e a rotina por demonstração (35.9). É tudo JavaScript/Node, então seria reescrito em Rust, valendo como desenho, não como código.
- Já no plano: Parcialmente: 37.12 (skills completas), 34.8 (skill gerada a partir de CLI verificada por execução), 34.24 (navegador com refs) e 35.9 (rotina por demonstração) cobrem o domínio; o mecanismo de runner com escalonamento de sinais e artefatos não está coberto

✓ Verifica se o Playwright está instalado resolvendo o módulo e sai com erro orientando `npm run setup` antes de executar — `skills/playwright-skill/run.js` · `ensurePlaywright`
✓ Salva o script executado em um diretório configurado por `PW_SCRIPT_DIR`, evitando sobrescrever com sufixo de timestamp — `skills/playwright-skill/run.js` · `saveScript`
✓ Filho roda com o cwd do chamador e `NODE_PATH` apontando para os node_modules da skill; sinais SIGINT/SIGTERM são repassados e escalados para SIGKILL após 2 s se o filho não sair — `skills/playwright-skill/run.js` · `run`
✓ Modo `-e` injeta prefixo com requires de playwright e helpers, executa o snippet em IIFE async, captura erro com stack e força flush de stdout/stderr antes de sair — `skills/playwright-skill/run.js` · `run`
✓ Lança chromium/firefox/webkit escolhido por `PW_BROWSER`, headless por `PW_HEADLESS`, canal e executável por env, e adiciona `--no-sandbox` só quando rodando como root — `skills/playwright-skill/lib/helpers.js` · `launchBrowser`
✓ Descarta banners de cookies tentando seletores comuns de aceitação com timeout dividido entre eles — `skills/playwright-skill/lib/helpers.js` · `handleCookieBanner`
✓ Detecta servidores de desenvolvimento locais sondando portas comuns (3000, 5173, 8080 etc.) via HTTP HEAD e devolve URLs ordenadas — `skills/playwright-skill/lib/helpers.js` · `detectDevServers`
✓ Captura screenshot full-page por padrão, salvando em `PW_ARTIFACT_DIR` ou tmpdir com nome timestampado — `skills/playwright-skill/lib/helpers.js` · `takeScreenshot`

### mendableai/firecrawl-mcp-server — garimpar

- Código: 145 arquivos, 264 KB; linguagens: ts 37 arq., mjs 4 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de desenho para o F27A (servidor MCP completo): extensões e tasks do protocolo 2026-07-28, outputSchema por ferramenta com aprovação, guarda de ferramenta por sessão, e sobretudo o orçamento de tokens de saída com preview + nextTool (relacionado ao 25.2/35.8). Os testes de snapshot de contrato e os scripts de diff de superfície (stdio-surface-diff.mjs) são um bom padrão para o aceite do F27A.
- Já no plano: 27.1-27.7 (servidor MCP) cobrem o núcleo; os mecanismos a garimpar conectam-se a 25.2, 35.8 e ao aceite do F27A

✓ Runtime MCP próprio que serve stdio, Streamable HTTP stateless e SSE legado por cima do SDK oficial, com versão 'modern' do protocolo — `src/mcp/runtime.ts` · `McpExtension`
✓ Definição de ferramenta com outputSchema, annotations (readOnlyHint/destructiveHint), canList e beforeValidate antes da validação — `src/server.ts` · `ToolDefinition`
✓ Resultado adiado por ferramenta: 'task' (job aceito, servido por TaskHandler) e 'input_required' para multi round-trip — `src/mcp/runtime.ts` · `DeferredResult`
✓ Orçamento de tokens na saída: resultados acima de 20k tokens estimados ficam retidos num workspace e a ferramenta recebe só preview paginado com nextTool — `src/alexandria-output.ts` · `previewItem`
✓ Skills de biblioteca com catálogo carregável, criação/cópia de skills e navegação nextTool para ler o SKILL.md — `src/alexandria.ts` · `saveSkillSchema`
✓ Tokens de feedback por sessão com TTL, limite de 20 e eviction de sessões no registro — `src/alexandria-feedback-tokens.ts` · `FeedbackTokenRegistry`
✓ Hooks de serviço (autenticação, credencial de saída, tool guard, OAuth de recurso protegido RFC 9728) acoplados ao núcleo sem dependência reversa — `src/service/index.ts` · `createServiceHooks`
✗ Testes de snapshot de contrato para cada perfil (hosted, self-hosted, stdio keyless) das definições de ferramentas — `tests/contract-snapshot.test.mjs` · `contract-snapshots/tool-definitions.json`

### ibelick/ui-skills — descartar

- Código: 314 arquivos, 164 KB; linguagens: ts 78 arq., tsx 78 arq., mjs 9 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada (o conteúdo das skills de UI é genérico e o código é de site publicador em TypeScript/Astro, não do domínio Rust do zylos; no máximo serviria de inspiração para o formato de catálogo de skills, já coberto pelo plano)
- Já no plano: F37 37.12 (skills completas), 34.8/34.9 (skills geradas e pacote de método) e 32.9 (integridade de skills) já cobrem o lado de skills; nada aqui adiciona mecanismo novo

✓ Middleware do site injeta cabeçalhos de segurança (CSP, X-Frame-Options), negociação de conteúdo para Markdown e um header Link de descoberta para agentes em toda resposta não pré-renderizada — `src/middleware.ts` · `onRequest`
✓ API da biblioteca de skills resolve sessão via Better Auth e delega o manuseio do pedido a um manipulador HTTP com store própria, recusando com 503 se autenticação não estiver configurada — `src/pages/api/library/index.ts` · `handleLibraryRequest`
✓ Catálogo curado de agentes (Claude Code, Cursor, Codex etc.) é apenas uma lista estática de metadados com caminhos de instalação de skills, sem lógica de execução — `src/data/agents.ts` · `agents`
✓ Coleções temáticas de skills de UI definidas como dados declarativos (slug, playbook, lista de skills, capacidades do agente), conteúdo e não código — `src/data/collections.ts` · `collections`
✓ Diretório de design systems também é só tipagem e dados estáticos de curadoria (nome, URLs, coleção) — `src/data/design-systems.ts` · `designSystems`
✓ Índice de design-md carregado de JSON com mapa por slug para lookup — `src/data/design-md.ts` · `designMdBySlug`
✓ Tipos de diretório (DirectoryLink) e listas de links de navegação entre diretórios, sem mecânica de agente — `src/data/directory-links.ts` · `DirectoryLink`

### igor-koricanac/claude-image-scan — descartar

- Código: 7 arquivos, 3 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada além da ideia de escanear imagens de contêiner com Trivy, que poderia entrar como dependência/ferramenta no F17 (executores Docker/Podman) sem reaproveitar este código — o script é bash de 3 KB, não portável para o zylos.
- Já no plano: não (F17 cobre executores Docker/Podman e o F26 cobre segurança, mas nenhum item prevê scan de vulnerabilidades de imagem; mesmo assim o código em si não vale garimpo)

✓ Script bash que detecta o runtime de contêiner disponível (docker com daemon ativo, senão podman) antes de construir a imagem — `scripts/scan.sh` · `RUNTIME`
✓ Constrói a imagem a partir do Dockerfile informado, usando o diretório do Dockerfile como contexto de build — `scripts/scan.sh` · `BUILD_CONTEXT`
✓ Executa o scanner Trivy como contêiner (aquasec/trivy:latest) gerando resultados em JSON com severidades CRITICAL,HIGH,MEDIUM,LOW — `scripts/scan.sh` · `SCAN_TAG`
✓ Para podman, salva a imagem em tar (podman save) e escaneia com --input em vez do socket do Docker — `scripts/scan.sh` · `image.tar`
✓ Função de limpeza registrada com trap EXIT que remove as imagens temporárias e o diretório temporário — `scripts/scan.sh` · `cleanup`
✓ No caminho docker, monta /var/run/docker.sock no contêiner do Trivy para escanear a imagem local — `scripts/scan.sh` · `docker.sock`
✓ Resultado final copiado para arquivo temporário único e impresso na última linha do stdout — `scripts/scan.sh` · `RESULTS_FILE`

### illarion/claude-jira-skill — descartar

- Código: 47 arquivos, 39 KB; linguagens: go 20 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: o zylos não tem integração Jira no plano, e uma integração equivalente se faria via ferramenta HTTP/OpenAPI (F28.8) ou MCP, não portando essa CLI Go. No máximo, o padrão de atribuição de desenvolvedor/testador por changelog é uma ideia isolada sem encaixe nas fases atuais.
- Já no plano: não

✓ CLI em Go com subcomandos fetch/search/comment/create/update/transition/assign/link/call/digest/auth, substituindo scripts Python — `main.go` · `commands.Fetch`
✓ Cliente REST de Jira com Basic auth, retry de 429 com Retry-After/backoff exponencial e renderização legível de erros — `internal/client/client.go` · `func (c *Client) do`
✓ Conversor bidirecional entre markup leve e documentos ADF do Jira Cloud, com extração de anexos — `internal/adf/adf.go` · `TextToADF`
✓ Busca JQL com paginação por cursor no endpoint /rest/api/3/search/jql — `internal/client/client.go` · `func Search`
✓ Credenciais por árvore de diretórios, achadas subindo a hierarquia a partir do diretório de trabalho — `internal/config/config.go` · `func Find`
✓ Relatório de digest por período atribuindo desenvolvedor/testador/revisor via changelog do ticket — `internal/digest/digest.go` · `func BuildJSON`
✓ Helpers para JSON não tipado incluindo objeto com ordem de inserção preservada — `internal/jx/jx.go` · `type Ordered`
✗ Skill do Claude Code empacotada como plugin de marketplace do Claude — `skills/jira/SKILL.md` · `SKILL.md`

### ironyjk/health-framework — descartar

- Código: 33 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore não contém nenhum arquivo de código executável; a seção de trechos diz 'nenhum arquivo de código encontrado' e bytes de código = nenhuma — `README.md` · `health-framework`
✓ Skill de fitness inclui um prompt de roteamento em Markdown — `fit/router_prompt.md` · `router`
✓ Domínios cobertos são dieta, treino, sono e saúde ocupacional, não agentes de IA — `sleep-foundations/SKILL.md` · `sleep`
✓ Licença MIT na raiz do repositório — `LICENSE` · `MIT`
✗ Repositório estruturado como pacote de skills para plugin Claude, com plugin.json na pasta .claude-plugin — `.claude-plugin/plugin.json` · `plugin`
✗ Cada skill tem SKILL.md e uma referência foundation.md de conteúdo (ex.: biomarcadores sanguíneos) — `blood-biomarkers/SKILL.md` · `SKILL.md`

### ironyjk/software-framework — descartar

- Código: 37 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório é um plugin do Claude Code empacotado com plugin.json e nenhum código fonte — `.claude-plugin/plugin.json` · `plugin.json`
✗ Coleção de 14 skills de engenharia de software só em Markdown (api-design, ddd, hexagonal, owasp-security etc.) — `api-design/SKILL.md` · `SKILL.md`
✗ Cada skill tem apenas um arquivo de referência textual foundation.md — `owasp-security/references/foundation.md` · `foundation.md`
✗ Conteúdo de prompt, não de código, como router_prompt.md — `code/router_prompt.md` · `router_prompt.md`
✗ Docs bilíngues README.md e README.ko.md sem implementação — `README.ko.md` · `README.ko.md`
✗ Licença MIT, sem trechos de código fontes nos trechos centrais — `LICENSE` · `LICENSE`

### ix-infrastructure/ix-claude-plugin — descartar

- Código: 85 arquivos, 42 KB; linguagens: sh 17 arq., py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco além de padrões de design já previstos: a ideia de ledger por turno de injeções de contexto e de redação de segredos em logs ecoa itens que o plano já tem. O código é Bash acoplado à CLI fechada `ix` e ao formato de hooks do Claude Code, não reaproveitável direto em Rust.
- Já no plano: F37 37.3 (ganchos do laço do agente), 37.12 (skills), 37.9; parcialmente F14 (14.5/14.6 rastro por chamada)

✓ Hooks PreToolUse interceptam comandos grep/rg do Bash e injetam contexto de definição/callers via additionalContext, mas ficam desligados por padrão e exigem a CLI externa `ix` — `hooks/ix-bash.sh` · `ix_definition_context`
✓ Briefing de sessão injetado a cada prompt do usuário, com cache por projeto, orçamento de tempo e poda de seções vazias — `hooks/ix-briefing.sh` · `ix_budget_start`
✓ Ledger por turno registra cada injeção de contexto (ferramenta, chars, latência) e um hook de Stop gera resumo de atribuição a partir dele — `hooks/ix-annotate.sh` · `ix_ledger_last_turn`
✓ Hook PostToolUse que após edições roda `ix hook claude-post-edit` e reporta chamadores/importadores/testes dos símbolos alterados; classificador decide se um comando Bash escreve — `hooks/ix-dependents.sh` · `ix_bash_may_write`
✓ Captura de erros local em JSONL com redação de segredos (Bearer, ghp_, sk-, API_KEY) e fingerprint estável — `hooks/ix-errors.sh` · `ix_capture_async`
✓ Registro do plugin como plugin local do Claude Code editando installed_plugins.json e settings.json via Python embutido — `install-local.sh` · `PLUGIN_KEY`
✓ Suite de testes em shell com fixtures JSON de entradas de hook e saídas do ix, validando estrutura do plugin e execução a seco dos hooks — `test-local.sh` · `FAILURES`

### jeremylongshore/ui-ux-pro-max-skill — descartar

- Código: 117 arquivos, 70 KB; linguagens: ts 10 arq., py 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa motor de busca BM25 próprio (tokenização, IDF, ranking) sobre CSVs de guias de estilo UI/UX — `src/ui-ux-pro-max/scripts/core.py` · `BM25`
✓ Detecta domínio da consulta por palavras-chave (cor, chart, landing, ux, tipografia etc.) antes de buscar — `src/ui-ux-pro-max/scripts/core.py` · `detect_domain`
✓ Gera recomendação completa de design system agregando buscas de múltiplos domínios com regras de raciocínio de CSV — `src/ui-ux-pro-max/scripts/design_system.py` · `DesignSystemGenerator`
✓ Gera recomendação completa de design system agregando buscas de múltiplos domínios com regras de raciocínio de CSV — `src/ui-ux-pro-max/scripts/design_system.py` · `generate_design_system`
✓ CLI Node (commander) que instala a skill para 16 assistentes de IA (claude, cursor, codex, windsurf etc.) via templates ou download de release no GitHub — `cli/src/commands/init.ts` · `initCommand`
✓ Mapeia pastas de instalação legadas por assistente (ex.: '.claude', '.cursor', '.factory') para compatibilidade com installs por ZIP — `cli/src/types/index.ts` · `AI_FOLDERS`
✓ CLI Python de busca com modos domínio, stack e design-system, com persistência Master + Overrides em arquivos markdown — `src/ui-ux-pro-max/scripts/search.py` · `search_stack`
✓ Formata a saída do design system como caixa ASCII estilo MCP — `src/ui-ux-pro-max/scripts/design_system.py` · `format_ascii_box`

### jordanbeardedmgmt/vibe-coding-plugin — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Skill em Markdown (documento, não implementação) — `skills/schema-first.md` · `schema-first`
✗ Repositório com 5 arquivos e 0 KB de código; nenhuma linguagem de programação detectada — `README.md` · `plugin.json`
✗ Manifesto de plugin do Claude Code, não código Rust — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill em Markdown (documento, não implementação) — `skills/build-queue.md` · `build-queue`
✗ Sem trechos de código centrais: o resumo declara '(nenhum arquivo de código encontrado)' — `LICENSE` · `LICENSE`

### jpvt1977/n360-marketplace — descartar

- Código: 16 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de código; no máximo os textos das skills (TDD, large-feature, operating-standard) poderiam inspirar conteúdo de skills do item 37.12, o que o plano já cobre.
- Já no plano: 37.12 (skills completas) e 32.9/35.4 (integridade e assinatura de plugins/skills) já cobrem o que este repositório tangencia

✓ Repositório com 16 arquivos e zero bytes de código em qualquer linguagem; nenhum arquivo fonte foi identificado — `README.md` · `n360-marketplace`
✓ Mercado de plugins no formato Claude Plugin, com manifesto de marketplace — `.claude-plugin/marketplace.json` · `marketplace`
✓ Skill em Markdown puro de verificação pós-implantação, sem lógica executável — `plugins/n360-app-release/skills/post-deploy-verification/SKILL.md` · `post-deploy-verification`
✓ Skill de TDD descrita apenas como documento de instruções — `plugins/n360-engineering/skills/tdd/SKILL.md` · `tdd`
✓ Hooks de pre-commit configurando apenas ferramentas de lint existentes — `.pre-commit-config.yaml` · `pre-commit`
✗ Plugin n360-engineering empacotado via manifesto de plugin — `plugins/n360-engineering/.claude-plugin/plugin.json` · `plugin`
✗ Regras Semgrep e gitleaks para o próprio repositório, não para um produto — `.semgrep/n360-base.yaml` · `n360-base`

### jshchnz/claude-code-scheduler — descartar

- Código: 1484 arquivos, 43 KB; linguagens: ts 18 arq., sh 6 arq., py 1 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Apenas ideias menores: histórico append-only JSONL com limpeza por retenção poderia inspirar detalhes do livro de evidências, e o esquema de gatilho cron com fuso horário cabe no item 32.7 (agenda.acordar_em). Nada estrutural, pois o zylos já planeja daemon (F20), supervisor e agendamento próprio em Rust.
- Já no plano: F20 (daemon/serviço do sistema, 20.1–20.7), 32.7 (agendamento do bot), 34.12 (gatilhos por evento), F26 (log/rotação já via tracing-appender em 20.4)

✓ Exporta utilitários de agendamento multiplataforma, histórico de execuções, cron e worktrees como biblioteca TypeScript — `src/index.ts` · `getScheduler`
✓ Escolhe agendador nativo por SO: launchd no macOS, crontab no Linux e Task Scheduler no Windows — `src/schedulers/index.ts` · `getSchedulerName`
✓ Histórico de execuções gravado como JSONL append-only com validação por esquema Zod — `src/history/index.ts` · `recordExecution`
✓ Rotatividade e limpeza de logs com retenção de 30 dias e backup de 10 MB — `src/logs/index.ts` · `rotateLogIfNeeded`
✓ Cria worktree git com branch nova por tarefa e commit/push do resultado — `src/vcs/index.ts` · `createWorktree`
✓ Define tarefas agendadas com gatilho cron, timeout, variáveis de ambiente e opção skipPermissions — `src/types.ts` · `ScheduledTaskSchema`
✓ Config de agendamentos global e por projeto mescladas, com precedência do projeto — `src/config.ts` · `loadMergedConfig`

### juliuszfedyk/dev-journal — descartar

- Código: 17 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório com 17 arquivos e zero bytes de código em qualquer linguagem; nenhum arquivo de código encontrado nos trechos centrais — `README.md` · `journal`
✗ Empacotado como plugin do Claude Code para marketplace, não como biblioteca ou serviço — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Funcionalidade entregue como skill em Markdown, não como implementação executável — `skills/journal/SKILL.md` · `SKILL.md`
✗ Histórico do projeto é uma série de entradas de journal em Markdown documentando mudanças (ex.: adicionar licença, política de privacidade, correções) — `docs/journal/2026-03-13--001-journal-initialized.md` · `2026-03-13--001-journal-initialized`
✗ Guia de uso do journal em documentação pura — `docs/journal/GUIDE.md` · `GUIDE.md`
✗ Documento de política de privacidade, sem lógica associada — `PRIVACY.md` · `PRIVACY.md`

### kazdenc/builder-skills — descartar

- Código: 69 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Coleção de skills de design com subpastas de ajuste, frameworks, hardening, refine e review, todas como documentação — `.claude/skills/design/review/audit/SKILL.md` · `audit`
✓ Skills de desenvolvimento cobrindo deploy, frameworks (api-design, typescript-patterns, vercel-react-best-practices), review e test — `.claude/skills/dev/review/security-scan/SKILL.md` · `security-scan`
✓ Skills de produto com frameworks como jtbd e lean-canvas, incluindo arquivos de referência em texto — `.claude/skills/product/frameworks/lean-canvas/SKILL.md` · `lean-canvas`
✓ Contém apenas uma ferramenta de agente documentada (agent-browser) como SKILL.md, sem implementação — `.claude/skills/tools/agent-browser/SKILL.md` · `agent-browser`
✗ A árvore inteira é composta de arquivos SKILL.md e referências .md, sem nenhum arquivo de código (.rs, .ts, .py etc.) — `.claude/skills/design/frameworks/frontend-design/SKILL.md` · `SKILL.md`
✗ Não há trechos de código-fonte: o resumo declara 'nenhum arquivo de código encontrado' e 'Linguagens (bytes de código): nenhuma' — `README.md` · `README.md`
✗ Há um guia de skills em texto e uma licença MIT, mas nenhum mecanismo de código associado — `SKILL-GUIDE.md` · `SKILL-GUIDE.md`

### keeperhub/claude-plugins — descartar

- Código: 20 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore tem 20 arquivos e nenhum de código; os únicos arquivos funcionais são JSON de marketplace e workflows de CI — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ O plugin keeperhub declara um servidor MCP externo via .mcp.json, sem implementação própria no repo — `plugins/keeperhub/.mcp.json` · `.mcp.json`
✗ Skills são apenas arquivos de instruções em Markdown (ex.: monitor de execução) — `plugins/keeperhub/skills/execution-monitor/SKILL.md` · `SKILL.md`
✗ Comandos do plugin são prompts em Markdown, não código — `plugins/keeperhub/commands/login.md` · `login.md`
✗ O workflow valida o marketplace, não executa lógica do produto — `.github/workflows/validate-plugin.yml` · `validate-plugin.yml`
✗ Workflow de sincronização de marketplace, infraestrutura de publicação — `.github/workflows/sync-marketplace.yml` · `sync-marketplace.yml`

### knowledgepa3/gia-eu-ai-act — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório contém só 4 arquivos, todos documentação/metadados, sem bytes de código em nenhuma linguagem — `README.md` · `README.md`
✗ Único conteúdo funcional é um skill markdown de verificação rápida do EU AI Act — `skills/eu-ai-act-quick-check/SKILL.md` · `SKILL.md`
✗ Empacotado como plugin do Claude (manifesto de plugin, não biblioteca Rust) — `.claude-plugin/plugin.json` · `plugin.json`
✗ Licença MIT — `LICENSE` · `LICENSE`

### knowledgepa3/gia-prospecting-engine — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore contém apenas 4 arquivos e nenhum arquivo de código fonte; linguagens (bytes de código) = nenhuma — `README.md` · `README`
✗ Manifesto de plugin do Claude, não biblioteca executável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Definição de skill em Markdown para prospecção de leads, sem implementação — `skills/find-leads/SKILL.md` · `SKILL.md`
✗ Licença MIT presente, mas não há nada para licenciar de aproveitável — `LICENSE` · `LICENSE`

### kwsalem/marketingskills — descartar

- Código: 289 arquivos, 49 KB; linguagens: js 62 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cada CLI é um wrapper Node de API REST de marketing que lê chave de variável de ambiente e faz fetch HTTP com saída JSON — `tools/clis/activecampaign.js` · `api`
✓ Parser de argumentos de linha de comando repetido inline em cada CLI — `tools/clis/amplitude.js` · `parseArgs`
✓ Script que sincroniza marketplace.json e README varrendo skills/ e extraindo frontmatter YAML — `.github/scripts/sync-skills.js` · `parseFrontmatter`
✓ Validador próprio de skills conforme a especificação Agent Skills (nome, description, tamanho, estrutura) — `validate-skills.sh` · `SKILLS_DIR`
✓ Validação alternativa usando a biblioteca oficial skills-ref dos agentskills — `validate-skills-official.sh` · `skills-ref`
✓ Função que atualiza o catálogo de plugins lendo e reescrevendo marketplace.json — `.github/scripts/sync-skills.js` · `updateMarketplace`
✗ Conteúdo dominante são ~40 skills em Markdown com evals.json e references/, ou seja documentação, não código de mecanismo — `skills/cold-email/references/follow-up-sequences.md` · `benchmarks`

### lasuillard/raindrop-sync-chrome — descartar

- Código: 143 arquivos, 11 KB; linguagens: ts 45 arq., svelte 11 arq., js 2 arq., mjs 1 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Composição raiz que monta a sincronização como RaindropAdapter (fonte) para ChromeAdapter (alvo) — `src/app.ts` · `SyncService`
✓ Executor de sincronização que produz um SyncReport a partir de um plano de ações — `src/lib/sync/executor.ts` · `SyncExecutor`
✓ Planejamento de sync com otimizador de plano e tipos de ação (criar/atualizar/deletar bookmark ou pasta) — `src/lib/sync/plan.ts` · `SyncPlanOptimizer`
✓ Ações de sincronização tipadas: criar bookmark, criar pasta, atualizar, deletar — `src/lib/sync/index.ts` · `SyncActionCreateBookmark`
✓ Analisador de diferenças entre árvores de bookmarks antes de gerar o plano — `src/lib/sync/diff.ts` · `SyncDiffAnalyzer`
✓ Adaptadores de provedor com interfaces de leitura/escrita (padrão adapter para fontes de dados) — `src/lib/sync/adapter.ts` · `ReadableAdapter`
✓ Framework de migrações versionadas da configuração com verificação shouldMigrate antes de rodar — `src/migrations/main.ts` · `doMigrate`
✗ E2E com Playwright cobrindo popup, options e service worker, incluindo persistência de configurações — `e2e/service-worker.test.ts` · `e2e/service-worker`

### leadfeeder/leadfeeder-mcp-plugin — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório contém 12 arquivos, todos documentação/configuração, sem bytes de código em nenhuma linguagem — `README.md` · `Leadfeeder MCP Plugin`
✓ Pacote é registrado como plugin do marketplace do Claude Code via metadata JSON, não como implementação — `.claude-plugin/plugin.json` · `plugin`
✓ Arquivo .mcp.json aponta para o servidor MCP do Leadfeeder (integração SaaS de terceiros) — `.mcp.json` · `mcpServers`
✓ Skills são instruções em Markdown para fluxos de vendas (adicionar ao pipeline, briefing diário de visitantes, outreach) — `skills/daily-visitor-brief/SKILL.md` · `daily-visitor-brief`
✓ Skill de busca de comprador usa a API do Leadfeeder, sem lógica própria no repo — `skills/find-my-buyer/SKILL.md` · `find-my-buyer`
✓ Skill de onboarding para começar a usar o plugin — `skills/a-getting-started/SKILL.md` · `a-getting-started`
✗ Licença Apache-2.0 declarada com arquivo NOTICE — `LICENSE` · `Apache-2.0`

### leonxlnx/taste-skill — descartar

- Código: 1665 arquivos, 1223 KB; linguagens: mjs 10 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada essencial ao núcleo Rust; no máximo, a ideia de um 'gate' de qualidade que bloqueia o fim do turno do agente e a geração de skills a partir de assets parametrizados têm paralelos já planejados (35.1, 34.8, 37.12).
- Já no plano: não (parcialmente tangenciado por 34.8, 37.12 e F30, mas nada específico deste repo)

✓ Skill empacotada como plugin de agentes de código, com scripts Node que inspecionam e 'lintam' a cópia textual de páginas HTML (slop words, frases de plantão, resíduo de chatbot) — `skills/taste-skill/scripts/copy-lint.mjs` · `readHtml`
✓ Portão de qualidade que roda Chrome headless e bloqueia o Stop hook do agente enquanto houver FAILs, com waivers e rodadas — `skills/taste-skill/scripts/gate.mjs` · `traceEntry`
✓ CLI que sorteia efeitos visuais por tipo de página e paleta, com histórico e orçamento de contextos WebGL — `skills/taste-skill/scripts/effects.mjs` · `dealEffects`
✓ CLI de 'momentos criativos' com auditoria de página, captura de telas em Chrome headless (SwiftShader) e orçamento de WebGL — `skills/taste-skill/scripts/moments.mjs` · `pageKind`
✓ Resolvedor de ícones de marca/arquivo com fontes fixadas no jsDelivr, cache fora do site e créditos de licença por ícone — `skills/taste-skill/scripts/icons.mjs` · `resolveIcon`
✓ Instalador que cria symlinks (e junctions no Windows) das skills nos diretórios do Claude Code e Codex, lendo o frontmatter dos SKILL.md — `install.sh` · `install_name`
✗ Biblioteca de componentes/efeitos como assets estáticos HTML/CSS/JS com meta.json, não código de sistema ou infraestrutura — `skills/taste-skill/assets/components/fx-chart/component.js` · `component.js`

### libjpeg-turbo/libjpeg-turbo — descartar

- Código: 629 arquivos, 139 KB; linguagens: c 272 arq., h 52 arq., cc 11 arq., java 6 arq., sh 1 arq.; licença detectada: BSD (modelo: BSD (IJG/BSD-3 estilo libjpeg-turbo, conforme LICENSE.md e README.ijg))
- Serve ao zylos: nada
- Já no plano: não

✓ Testa limites de dimensão e overflow de 32 bits nos módulos de I/O de imagem (BMP, GIF, PNG, PPM) — `src/bmpsizetest.c` · `test_read_BMP`
✓ Define tabela de códigos de erro/mensagem dos aplicativos cjpeg/djpeg para BMP, GIF, PNG, PPM e Targa — `src/cderror.h` · `JMESSAGE`
✓ Monitor de progresso que aborta quando o número de scans excede o máximo configurado — `src/cdjpeg.c` · `progress_monitor`
✓ Interface de objetos para módulos de decodificação de arquivo de entrada do cjpeg, com campo max_pixels — `src/cdjpeg.h` · `cjpeg_source_struct`
✓ CLI do compressor JPEG que seleciona o módulo de leitura pelo primeiro byte do arquivo (BMP, GIF, PNG, PPM, Targa) — `src/cjpeg.c` · `select_file_type`
✓ CLI do descompressor com recorte (-crop), pulo de linhas (-skip) e limite de scans — `src/djpeg.c` · `parse_switches`
✓ Conversão CMYK<->RGB marcada como adequada apenas para testes — `src/cmyk.h` · `rgb_to_cmyk`

### likeahuman-ai/coding-standards — descartar

- Código: 27 arquivos, 3 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O único código executável é um instalador bash legado que copia pastas de skills para ~/.claude/skills, com backup da versão anterior — `legacy/setup.sh` · `SKILLS_DIR`
✓ O instalador itera sobre uma lista fixa de skills (coding-standards, coding-interview, lint, organize) e conta os arquivos instalados — `legacy/setup.sh` · `INSTALLED`
✓ O instalador apenas sugere (grep) referenciar coding-standards no CLAUDE.md, sem escrever nada automaticamente — `legacy/setup.sh` · `CLAUDE_MD`
✓ O conteúdo da suíte são regras/checklists em Markdown (qualidade TypeScript, arquitetura de componentes, segurança, organização de arquivos), sem lógica programática — `skills/coding-standards/SKILL.md` · `SKILL.md`
✗ Existe um manifesto de plugin Claude (.claude-plugin/plugin.json) para distribuição como plugin, não um runtime — `.claude-plugin/plugin.json` · `plugin.json`
✗ Sem arquivo de licença e sem código além de 1 script shell (~3 KB no total) — `legacy/README.md` · `README.md`

### linq-lab/linq-alpha-plugin — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada. Não há código, apenas skills em Markdown e manifestos JSON do marketplace do Claude; os mecanismos que ele pressupõe (MCP, skills) já são cobertos e superados pelo plano.
- Já no plano: não

✗ Repositório sem bytes de código em nenhuma linguagem; nenhum trecho de código foi encontrado nos arquivos — `README.md` · `(nenhum símbolo — arquivo sem código)`
✗ Só há arquivos de manifesto/configuração do marketplace de plugins do Claude, sem lógica — `.claude-plugin/marketplace.json` · `(nenhum símbolo — JSON de manifesto)`
✗ Plugin declarado apenas via metadados, sem implementação — `plugins/linq-alpha/.claude-plugin/plugin.json` · `(nenhum símbolo — JSON de manifesto)`
✗ Configuração de servidores MCP em JSON puro, sem cliente/servidor MCP implementado — `plugins/linq-alpha/.mcp.json` · `(nenhum símbolo — JSON de configuração)`
✗ Skills são só instruções em Markdown (setup, research, remove), não código — `plugins/linq-alpha/skills/setup/SKILL.md` · `(nenhum símbolo — Markdown)`
✗ Skill 'research' também é documentação textual, não mecanismo — `plugins/linq-alpha/skills/research/SKILL.md` · `(nenhum símbolo — Markdown)`
✗ Skill 'remove' apenas texto, sem lógica associada — `plugins/linq-alpha/skills/remove/SKILL.md` · `(nenhum símbolo — Markdown)`

### mabu-of-sapporo/the-life-edit — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: 37.12/37.13 tratam de skills e subagentes declarados, mas este repo não traz implementação que acrescente

✓ Repositório sem qualquer linguagem de código, apenas Markdown e JSON de plugin — `README.md` · `think-with-you`
✓ Skill em Markdown dirigida a agentes de prompt, sem implementação — `think-with-you-v6/SKILL.md` · `think-with-you`
✓ Guia bilíngue (en/ja) apenas documental — `think-with-you-v6/GUIDE_en.md` · `think-with-you`
✗ Manifesto de plugin do Claude com marketplace e skills, sem lógica executável — `.claude-plugin/plugin.json` · `plugin`

### marcinsufa/claude-watch-video — descartar

- Código: 68 arquivos, 126 KB; linguagens: py 17 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP em Python que envolve scripts CLI como ferramentas via subprocess argv-list, sem shell (proteção contra injeção) — `mcp-server/server.py` · `_spawn_script`
✓ Pipeline de processamento de vídeo com cache por etapa baseado em fingerprint de arquivos (size:mtime) e invalidação de dependências downstream — `scripts/_cache.py` · `step_fingerprint`
✓ Dedup de frames por hash perceptual (imagehash.phash) com proteção temporal e por janela de transcrição — `scripts/dedup.py` · `dedup`
✓ Download de vídeo via yt-dlp com fallback de legendas e preferência manual sobre automática — `scripts/fetch.py` · `fetch_url`
✓ Download de anexos Jira com sanitização de nome de arquivo, limite de tamanho e checagem de host https antes de enviar credenciais — `scripts/fetch_attachment.py` · `_download_one`
✓ Padrão de job não-bloqueante start/status com estado durável em _mcp_status.json para sobreviver a reinício do servidor MCP — `mcp-server/server.py` · `_background_tasks`
✓ Extração de keyframes com orçamento automático por duração do vídeo e modo de mudança de cena — `scripts/frames.py` · `auto_frame_budget`
✓ Eventos estruturados JSON-line em stderr para progresso do orquestrador — `scripts/_common.py` · `emit`

### markdtait/personal-context-loader — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (F37.2 e F37.12 já cobrem instruções de projeto e skills no zylos; este repo não acrescenta código a isso)

✗ Repositório sem nenhum byte de código em nenhuma linguagem; os 'trechos dos arquivos centrais' retornam vazio (nenhum arquivo de código encontrado) — `README.md` · `(nenhum símbolo — arquivo sem código)`
✗ Estrutura é um plugin do Claude Code com manifesto de marketplace, não uma biblioteca ou serviço — `.claude-plugin/marketplace.json` · `(JSON de manifesto, sem símbolos)`
✗ Hooks apenas injetam um prompt no início da sessão via arquivo Markdown, sem lógica executável — `hooks/session-start-prompt.md` · `(Markdown, sem símbolos)`
✗ Skills são apenas instruções em Markdown para recarregar/atualizar contexto, sem implementação — `skills/refresh-context/SKILL.md` · `(Markdown, sem símbolos)`
✗ Configuração de hooks apenas declarativa em JSON — `hooks/hooks.json` · `(JSON, sem símbolos)`
✗ Sem arquivo de licença — `README.md` · `(nenhum)`

### martelgpt10/blueprint — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório inteiro tem 7 arquivos e nenhum byte de código em nenhuma linguagem; nenhum trecho de código foi fornecido — `README.md` · `README`
✗ Skills são apenas documentos Markdown de checklist/processo (launch-checklist, post-mortem, product-spec, stack-architect), sem implementação executável — `skills/launch-checklist/SKILL.md` · `SKILL.md`
✗ Estrutura de plugin para Claude (.claude-plugin), não um crate/biblioteca Rust reaproveitável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Sem arquivo de licença — `.gitignore` · `.gitignore`

### mashathepotato/popper-probe — descartar

- Código: 32 arquivos, 5 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Valida arquivo hypothesis.md exigindo chaves de frontmatter e statuses fixos — `scripts/validate_hypothesis.py` · `REQUIRED_FRONTMATTER`
✓ Checa presença de seções obrigatórias variando conforme gate passed/failed — `scripts/validate_hypothesis.py` · `REQUIRED_SECTIONS_PASSED`
✓ Exige corpo não vazio em seções críticas — `scripts/validate_hypothesis.py` · `NON_EMPTY_SECTIONS_PASSED`
✓ Faz parse manual de frontmatter YAML simples — `scripts/validate_hypothesis.py` · `parse_frontmatter`
✓ Extrai corpos das seções por cabeçalho '## ' — `scripts/validate_hypothesis.py` · `section_bodies`
✓ Valida referências: arquivo existe e campo contribution obrigatório — `scripts/validate_hypothesis.py` · `validate`
✓ CLI com códigos de saída 0/1/2 — `scripts/validate_hypothesis.py` · `main`
✓ Testes pytest usam fixtures Markdown, sem lógica de runtime — `tests/test_validate_hypothesis.py` · `test_validate_hypothesis`

### mehmeteminduran/claude-session-handoff-plugin — descartar

- Código: 16 arquivos, 4 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de bloquear compactação sem um resumo recente e de re-injetar ponteiro de contexto pós-compactação é interessante, mas o zylos já planeja checkpoints/compactação (37.5, 37.6) e ganchos do laço do agente (37.3); sobraria só um detalhe de heurística de frescor por mtime, não um mecanismo novo.
- Já no plano: 37.3, 37.5, 37.6 (F37); parcialmente F14/F35

✓ Script de hook em bash com dois modos: precompact bloqueia /compact manual se não houver arquivo HANDOFF.md ou HANDOFF.<session>.md recente (mtime menor que 600s), e postcompact injeta no contexto o ponteiro para o handoff mais recente após compactação. — `hooks/handoff-guard.sh` · `precompact`
✓ Bloqueio de compactação é feito com exit 2 e mensagem no stderr, permitindo auto-compactação (checa trigger auto no JSON de stdin). — `hooks/handoff-guard.sh` · `STALE_SECONDS`
✓ Envolve a raiz do repositório via git rev-parse --show-toplevel com fallback para CLAUDE_PROJECT_DIR ou $PWD, para achar os arquivos de handoff. — `hooks/handoff-guard.sh` · `ROOT`
✓ Script que regenera .cursor/commands/*.md a partir de commands/*.md removendo frontmatter e substituindo $ARGUMENTS e Tool: claude-code por equivalentes do Cursor. — `scripts/sync-cursor.sh` · `sync`
✓ Configuração de hooks do plugin registrando os gatilhos PreCompact e SessionStart (source=compact) que chamam o guard. — `hooks/hooks.json` · `hooks`
✓ Comandos de slash para invocar handoff, listar handoffs e retomar sessão (documentação de prompt, não código). — `commands/handoff.md` · `handoff`

### mercadopago/mercadopago-claude-marketplace — descartar

- Código: 103 arquivos, 57 KB; linguagens: mjs 26 arq., py 4 arq., sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é um marketplace de skills/plugins de um provedor de pagamento. A ideia de hook que bloqueia vazamento de segredos e de tentativas de compra duráveis com idempotência já existe no plano; no máximo, os testes em subprocesso do hook servem de referência de estilo.
- Já no plano: F14.3 (egress), 35.7 (filtro de dados sensíveis), 32.4 (ações externas idempotentes), 32.9 e 35.4 (integridade/assinatura de plugins e skills)

✓ Gera um catálogo JSON (skills, agentes, comandos, hooks) varrendo frontmatter dos SKILL.md e plugin.json via regex, sem dependências externas — `scripts/generate_catalog.py` · `parse_frontmatter`
✓ Portão único de validação: confere JSONs, compila e roda testes Python, faz node --check nos scripts .mjs, valida plugins com o CLI do Claude e impõe exatamente 4 skills — `scripts/validate_repository.sh` · `claude plugins validate`
✓ Hook de segurança que escapa entradas de Write/Edit/Bash/Read contra padrões de segredo do Mercado Pago e bloqueia leitura de .env em projetos sinalizados, falhando fechado em JSON inválido — `plugins/mercadopago/hooks/validate_mp_credentials.py` · `bash_reads_secret_file`
✓ Testes de regressão do hook rodam o script como subprocesso e verificam códigos de saída 0/2 para cada tipo de chamada de ferramenta — `plugins/mercadopago/hooks/test_validate_mp_credentials.py` · `run_hook`
✓ Adapter de checkout framework-neutral com tentativa durável, chave de idempotência, marcação de resultado desconhecido e fingerprint SHA-256 do carrinho para nunca gerar segundo pagamento — `plugins/mercadopago-commerce/templates/mp_checkout_adapter.py` · `CheckoutAttemptStore`
✓ Hook de UserPromptSubmit que detecta mudança de versão do plugin e injeta aviso de uma linha no contexto da conversa — `plugins/mercadopago/hooks/check-version.sh` · `PLUGIN_ROOT`
✓ Scanner heurístico de CTAs de checkout em múltiplas linguagens/templating, com pontuação, exclusão de submits de formulário e saída JSON com status selected/ambiguous — `plugins/mercadopago/scripts/detect-checkout-cta.mjs` · `collectFiles`
✓ Inspecionador de AAR/ZIP/JVM em memória com orçamento de recursos, checagem de CRC e bloqueio de caminhos inseguros (zip-slip), sem extração no disco — `plugins/mercadopago/scripts/inspect-smartapps-sdk.mjs` · `readZip`

### mestevens/gtest-ios-framework — descartar

- Código: 41 arquivos, 150 KB; linguagens: h 21 arq., cc 9 arq.; licença detectada: sem arquivo de licença (modelo: Sem arquivo de licença no repositório; os fontes trazem cabeçalho BSD de 3 cláusulas do Google Test (Copyright 2005-2008 Google Inc.))
- Serve ao zylos: Nada. É um framework de testes unitários C++ para iOS, sem relação com agentes de IA, execução sandbox, memória/RAG ou qualquer parte do plano do zylos.
- Já no plano: não

✓ O repositório é o código-fonte do Google Test compilado como arquivo único via includes dos fontes internos — `gtest/src/gtest-all.cc` · `gtest.cc`
✓ Framework de testes C++ com suporte a death tests (subprocessos com fork/exec e verificação de saída/sinal) — `gtest/src/gtest-death-test.cc` · `ExitedWithCode`
✓ API de death test que informa se o código roda no processo filho — `gtest/src/gtest-death-test.cc` · `InDeathTestChild`
✓ Utilitário multiplataforma (Windows/macOS/QNX) de manipulação de caminhos de arquivo para saída XML de testes — `gtest/src/gtest-filepath.cc` · `FilePath::GetCurrentDir`
✓ Mecanismo interno de flags de linha de comando do runner de testes com salvar/restaurar de estado — `gtest/src/gtest-internal-inl.h` · `GTestFlagSaver`
✓ Implementação própria de regex POSIX/simples usada pelos death tests — `gtest/src/gtest-port.cc` · `RE::FullMatch`
✓ Impressor universal de valores para mensagens de falha, incluindo despejo de bytes do objeto — `gtest/src/gtest-printers.cc` · `PrintBytesInObjectTo`
✗ Adaptação para iOS: projeto Xcode com scheme compartilhado e um cabeçalho Objective-C++ próprio — `gtest.xcodeproj/xcshareddata/xcschemes/gtest.xcscheme` · `gtest.xcscheme`

### mhammond/pywin32 — descartar

- Código: 1778 arquivos, 143 KB; linguagens: cpp 439 arq., h 427 arq., py 371 arq., sh 1 arq., ps1 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (PSF-style historicamente, mas não confirmada na árvore))
- Serve ao zylos: nada
- Já no plano: não

✓ Aplicativo MDI PythonWin que gerencia janela principal, barra de status e manipuladores de comandos MFC via win32ui — `pythonwin/pywin/framework/app.py` · `CApp`
✓ Classe base de extensões Win32 no setup que define macros de compilação, delay-load de DLLs e flags de link MSVC/MinGW — `setup.py` · `WinExt`
✓ Cliente COM gerado dinamicamente com gencache e genpy para typelib do Windows — `com/win32com/client/__init__.py` · `gencache`
✓ Implementação em C++ do gateway COM que expõe objetos Python como servidores COM (IDispatch) — `com/win32com/src/PyGatewayBase.cpp` · `PyGatewayBase`
✓ Script PowerShell de cross-compile Linux→Windows usando MSYS2/MinGW para gerar wheels do pywin32 — `build_linux.ps1` · `Get-SystemIncludeFlags`
✓ Gerador de documentação em HTML Help (CHM) a partir de dumps AutoDuck — `AutoDuck/BuildHHP.py` · `main`
✓ Camada de servidores COM em Python com políticas de despacho e registro local — `com/win32com/server/policy.py` · `policy`
✓ Acesso a banco via ADO (COM) com constantes e utilitários de conexão — `adodbapi/adodbapi.py` · `adodbapi`

### mhattingpete/claude-skills-marketplace — descartar

- Código: 87 arquivos, 43 KB; linguagens: py 16 arq., sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada essencial: análise AST por metadados reforça a economia de tokens (25.2) e o mascaramento de segredos já existe no zylos (35.7); o formato de skills em Markdown já é coberto por 37.12/32.6.
- Já no plano: 25.2, 35.7, 37.12, 37.13, 27A/27.1 (MCP já no núcleo)

✓ Pacote Python que expõe operações de arquivos, análise AST, transformação e git como API importável — `execution-runtime/api/__init__.py` · `batch_refactor`
✓ Análise AST de Python que retorna apenas metadados de funções para economizar tokens — `execution-runtime/api/code_analysis.py` · `find_functions`
✓ Renomeia identificadores por regex com \b e cria backup antes de escrever — `execution-runtime/api/code_transform.py` · `rename_identifier`
✓ Operações de cópia/colagem por faixa de linhas com backup com timestamp — `execution-runtime/api/filesystem.py` · `paste_code`
✓ Wrappers subprocess de git (status/commit/push/branch) com timeout de 30s — `execution-runtime/api/git_operations.py` · `create_branch`
✓ Detector de PII/segredos com mascaramento de resultados, importado com fallback — `execution-runtime/execution_runtime/__init__.py` · `PIIDetector`
✓ Servidor MCP embutido com sandbox e detector de PII próprios — `execution-runtime/mcp-server/mcp_server.py` · `mask_secrets`
✗ Maior parte do repositório é SKILL.md em Markdown e templates HTML para diagramas/dashboards — `visual-documentation-plugin/skills/flowchart-creator/SKILL.md` · `svg_library`

### miggets7/claude-plugins — descartar

- Código: 43 arquivos, 43 KB; linguagens: py 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — a parte aproveitável (revisão de PR por agente) já está coberta pelo F37.1 e 37.17; o resto é automação de lojas de apps móveis que não faz parte do zylos
- Já no plano: F37 (37.1, 37.17)

✓ CLI de release com subcomandos init/prepare/translate/abort/ship em estado persistente fora do repositório — `release/byrt_release/cli.py` · `prepare`
✓ Verificações git antes de soltar a release: árvore limpa, branch igual à origin, tags por plataforma — `release/byrt_release/gitops.py` · `preflight`
✓ Geração e tradução dos textos de loja via claude -p com JSON schema estrito e sandbox de diretório vazio — `release/byrt_release/notes.py` · `ask_claude`
✓ Execução de comandos via Runner injetável para testes gravarem chamadas sem rodar nada — `release/byrt_release/stores.py` · `Runner`
✓ Leitura/escrita de versionName/versionCode em quatro formatos (.yaml/.kts/.plist/.pbxproj) com regex por sufixo — `release/byrt_release/versions.py` · `next_version`
✓ Estado de release persistido em ~/.cache com permissão 0600 e abort que restaura arquivos — `release/byrt_release/state.py` · `State`
✓ Checagem de permissão das chaves (chmod 600) antes de usar as credenciais das lojas — `release/byrt_release/config.py` · `load_config`
✓ Plugin de skill de verificação de PR do Claude, só markdown sem código — `pr-review-verifier/skills/verify-pr/SKILL.md` · `verify-pr`

### mikehasa/golive-skill — descartar

- Código: 232 arquivos, 60 KB; linguagens: ts 121 arq., mjs 9 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada direto hoje: o domínio (deploy SaaS, DNS, handover humano) não é escopo do zylos e é TypeScript, não Rust. Apenas o padrão 'plan aprovado por humano + apply por planId + saída JSON única com códigos de saída' ecoa o que o plano já faz melhor com o zylos-approval (F15) e o egress (F14).
- Já no plano: não

✓ CLI com comandos detect/menu/init/doctor/plan/apply/verify/status/handover que imprime um único documento JSON em stdout e usa códigos de saída 0/1/2 para o agente parsear — `src/cli.ts` · `parseArgs`
✓ Varredura offline e read-only do repositório: framework, provedores em uso, nomes de variáveis de ambiente referenciadas no código e rotas de webhook do Stripe, sem abrir arquivos .env reais — `src/detect/index.ts` · `detectRepo`
✓ Registro centralizado de adaptadores/links/checks, onde adicionar um provedor é criar um arquivo de adaptador e listá-lo; capacidades propagam para links e checks — `src/registry.ts` · `adapterById`
✓ Adaptador Cloudflare DNS via REST API com token escopado, cache de zoneId em state e recuperação de zone id obsoleto em erro 404/403 com uma re-resolução — `src/adapters/cloudflare.ts` · `findZone`
✓ Mesclagem correta de registros SPF conforme RFC 7208, com limite de 10 lookups DNS e rejeição de duplicar mecanismos com qualificador não-pass — `src/adapters/cloudflare-spf.ts` · `mergeSpf`
✓ Fluxo plan/apply: plano de passos com planId aprovado pelo humano, aplicação com --plan <id> --yes e passos destrutivos exigindo confirmações adicionais — `src/core/runner.ts` · `applyPlan`
✓ Desfazimento como plano inverso que lista apenas recursos criados pelo próprio golive, marcados por prefixo de propriedade — `src/cli.ts` · `buildTeardownPlan`
✗ Suite de testes extensa com fakes para provedores (Vercel, Supabase, Stripe, Netlify, Neon etc.) e testes de jornada de domínio e autenticação — `test/adapters/vercel.test.ts`

### mil-orb/claude-gauge — descartar

- Código: 20 arquivos, 41 KB; linguagens: js 4 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Renderiza barras ANSI coloridas de uso de contexto/rate limit a partir do JSON recebido no stdin — `statusline.js` · `colorSchemes`
✓ Lê tokens da sessão em transcritos JSONL de ~/.claude/projects com limite de 10 MB e fallback por mtime — `statusline.js` · `readTokensFromFile`
✓ Valida que o caminho do transcrito fica dentro de ~/.claude para evitar leitura arbitrária de arquivos — `statusline.js` · `readSessionTokens`
✓ Carrega configuração de config.json filtrando chaves permitidas e migrando bar_width antigo — `statusline.js` · `loadConfig`
✓ Script de benchmark medindo latência min/mediana/p95 do statusline via execFileSync — `scripts/bench.js` · `bench`
✓ Gera GIFs de demonstração capturando frames HTML com Playwright e codificando com gif-encoder-2 — `scripts/capture-gifs.js` · `createGif`
✓ Instala e desinstala o statusline editando o settings.json do Claude Code com backup — `scripts/setup.sh` · `ALREADY_SET`

### jmfullerton96/social-banner-plugin — indisponível

repositório inexistente ou privado

### jthack/threat-hunting-with-sigma-rules-skill — indisponível

repositório inexistente ou privado

### ke11/skills — indisponível

repositório inexistente ou privado

### kevin-wei-sudo/appstore-prep — indisponível

repositório inexistente ou privado

### kingmadellc/claude-plugins — indisponível

repositório inexistente ou privado

### kokoju007/orion-trading-plugin — indisponível

repositório inexistente ou privado

### kwag93/spot-orbit-plugin — indisponível

repositório inexistente ou privado

### kynosure-ai/norma-claude-skill — indisponível

repositório inexistente ou privado

### labs/skills — indisponível

repositório inexistente ou privado

### manual/gh_skill_search — indisponível

repositório inexistente ou privado
