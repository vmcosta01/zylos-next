# Catálogo — lote 068

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 7 · descartar 41 · indisponível 1 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [soyukke/ccguard](https://github.com/soyukke/ccguard) | garimpar | Guarda de segurança real e madura em Zig (hook PreToolUse estilo Claude Code) com pipeline de normalização anti-ofuscação, classes de regras e suíte de testes de ataque muito rica — mecanismo concreto e reaproveitável para o egress/classificador de risco do zylos, embora em linguagem errada (Zig, não Rust). |
| 2 | [steipete/macos-automator-mcp](https://github.com/steipete/macos-automator-mcp) | garimpar | Código TypeScript real de servidor MCP que executa AppleScript/JXA via osascript no macOS, mas o valor reutilizável (catálogo de scripts com substituição de placeholders) é próximo do que o plano já cobre como skills, e o servidor MCP em si já está na F27A. |
| 3 | [steipete/sweet-cookie](https://github.com/steipete/sweet-cookie) | garimpar | Código real e bem testado de leitura de cookies do navegador (Chrome/Edge/Firefox/Safari) com descriptografia por SO e DPAPI/Keychain/Keyring, útil para o modo navegador do desktop (32.14), mas em TypeScript, não Rust. |
| 4 | [steipete/sweetcookie](https://github.com/steipete/sweetcookie) | garimpar | Biblioteca Go real e completa de extração/descriptografia de cookies de navegadores (Chromium, Firefox, Safari) nos três SOs, mecanismo concreto que referencia o item 32.14 do plano (cookies importados com consentimento), mas em Go e não coberto como fase própria. |
| 5 | [steipete/sweetlink](https://github.com/steipete/sweetlink) | garimpar | CLI/daemon TypeScript de ponte navegador↔daemon com sessões autenticadas, console, screenshots e execução de script na página — mecanismos concretos que o plano só cobre parcialmente (32.13/32.14, navegador do agente). |
| 6 | [tarinagarwal/task-pilot](https://github.com/tarinagarwal/task-pilot) | garimpar | Agente de computer-use em TS/Python (não Rust) com um mecanismo concreto e reaproveitável: roteador de ações sem LLM via árvore de acessibilidade + fallback de visão, camada de segurança por tiers e loop de screenshots podado; nada disso está coberto pelo plano, embora a licença ausente seja bloqueio para cópia direta. |
| 7 | [thettwe/nyann](https://github.com/thettwe/nyann) | garimpar | Conjunto sólido de scripts bash operacionais para scaffold, hooks, undo e avaliação de repositórios — útil como referência de engenharia, mas é shell para fluxo de trabalho, não um mecanismo de agentes reaproveitável em Rust. |
| 8 | [sivajyothipamarthy/prompt-enhancer-pack](https://github.com/sivajyothipamarthy/prompt-enhancer-pack) | descartar | Apenas dois scripts shell de instalação e arquivos de skill em Markdown, sem código Rust ou mecanismo reaproveitável para o zylos. |
| 9 | [skobak/pix](https://github.com/skobak/pix) | descartar | Não há nenhum código real: são 3 arquivos (JSON de metadados e Markdowns), 0 bytes de código em nenhuma linguagem, sem licença. |
| 10 | [smol-ai/godmode](https://github.com/smol-ai/godmode) | descartar | App Electron em JS/TS que injeta prompts via webview em sites de chat (scraping de UI de navegador), sem mecanismo reaproveitável para um projeto Rust; código é majoritariamente boilerplate de Electron React Boilerplate. |
| 11 | [solana-labs/solana-program-library](https://github.com/solana-labs/solana-program-library) | descartar | Biblioteca de programas on-chain da Solana (tokens, governança, Merkle trees); nada de agentes de IA, gateway, CLI de agentes ou mecanismos reaproveitáveis ao zylos. |
| 12 | [sonatype/sonatype-guide-claude-plugin](https://github.com/sonatype/sonatype-guide-claude-plugin) | descartar | Sem nenhum código real: só Markdown, JSON de manifesto e referências; nada executável ou reaproveitável ao zylos. |
| 13 | [sourcegraph-community/sourcegraph-claudecode-plugin](https://github.com/sourcegraph-community/sourcegraph-claudecode-plugin) | descartar | Sem nenhum código: é só um pacote de skills/Markdown e configurações JSON para o Claude Code, sem lógica executável. |
| 14 | [soxoj/maigret](https://github.com/soxoj/maigret) | descartar | Ferramenta OSINT de busca de usuários em sites (Python/CLI/web Flask), domínio e arquitetura sem relação com o zylos (agentes de IA em Rust) e sem mecanismo reaproveitável não coberto pelo plano. |
| 15 | [spritecook/spritecook-claude-plugin](https://github.com/spritecook/spritecook-claude-plugin) | descartar | Plugin de skills para o serviço SpriteCook (sprites/tilesets) com um único script Python auxiliar de comparação de alfa; nada reaproveitável para o núcleo Rust do zylos. |
| 16 | [spyrae/gemini-plugin-cc](https://github.com/spyrae/gemini-plugin-cc) | descartar | Plugin JavaScript para Claude Code que envolve o Gemini CLI; mecanismos de job em segundo plano, gate de revisão e delegação a agente externo já estão cobertos pelo plano do zylos (F27, F37). |
| 17 | [stackql/stackql-skills](https://github.com/stackql/stackql-skills) | descartar | Repositório sem nenhum código real: só arquivos Markdown de skills e JSON de plugin do Claude, nada reaproveitável para o zylos. |
| 18 | [stayce/streamshortcut-cloudflare](https://github.com/stayce/streamshortcut-cloudflare) | descartar | Servidor MCP TypeScript (Cloudflare Workers) fino que só embrulha a API do Shortcut num tool único; nada de mecanismo reaproveitável e já coberto pelas fases MCP/OpenAPI do plano. |
| 19 | [stevysmith/santa-claude](https://github.com/stevysmith/santa-claude) | descartar | Plugin festivo (Natal) para Claude Code: só scripts bash de animação/ASCII e comandos em Markdown, sem mecanismo reaproveitável ao zylos. |
| 20 | [stuk88/mac-notes-mcp](https://github.com/stuk88/mac-notes-mcp) | descartar | Servidor MCP em TypeScript só para o app Notas do macOS via JXA/osascript, domínio estreito e plataforma que o zylos (Rust, Windows em primeiro lugar) não atinge; mecanismo nenhum é novo para o plano. |
| 21 | [subinium/claude-code-achievements](https://github.com/subinium/claude-code-achievements) | descartar | Gamificação (conquistas/notificações) para o Claude Code em shell/JS; nada mecanicamente aproveitável ao zylos e sem licença. |
| 22 | [sudarshanchaudhari/privacypilot](https://github.com/sudarshanchaudhari/privacypilot) | descartar | Não há nenhum código real: só arquivos Markdown de agentes/comandos/skills e templates HTML de documento, sem bytes de código em nenhuma linguagem. |
| 23 | [sudarshanchaudhari/privacypilot-claude-plugin-privacy-policy](https://github.com/sudarshanchaudhari/privacypilot-claude-plugin-privacy-policy) | descartar | Não há nenhum código real: 11 arquivos, todos documentação/config (0 KB de código, 'nenhum arquivo de código encontrado'), é só uma política de privacidade publicada como plugin. |
| 24 | [supabase/cli](https://github.com/supabase/cli) | descartar | CLI TypeScript (Effect/Bun) para o serviço Supabase — domínio e linguagem alheios ao zylos; nada de mecanismo de agente reaproveitável como código. |
| 25 | [sylinko/everywhere](https://github.com/sylinko/everywhere) | descartar | C# real e maduro, mas é um chat desktop com automação de UI/Avalonia; nada reaproveitável em Rust para o zylos e o plano já cobre o que há de relevante. |
| 26 | [t2o2/claude-code-ui](https://github.com/t2o2/claude-code-ui) | descartar | Monitor só de leitura de sessões do Claude Code (TypeScript/React), sem motor de agentes nem mecanismos reaproveitáveis que o plano não cubra |
| 27 | [tanchunsiong/videosdk-linux-gtk-quickstart](https://github.com/tanchunsiong/videosdk-linux-gtk-quickstart) | descartar | Quickstart em C++ para renderizar vídeo do Zoom Video SDK em GTK/SDL — sem relação com agentes de IA, Rust ou qualquer subsistema do zylos. |
| 28 | [tanchunsiong/videosdk-linux-qt-quickstart](https://github.com/tanchunsiong/videosdk-linux-qt-quickstart) | descartar | Demo Qt/C++ do Zoom Video SDK para videoconferência em Linux, sem relação com agentes de IA, Rust ou qualquer subsistema do zylos; além disso não há arquivo de licença. |
| 29 | [tanchunsiong/videosdk-windows-dotnet-desktop-framework-quickstart](https://github.com/tanchunsiong/videosdk-windows-dotnet-desktop-framework-quickstart) | descartar | Quickstart em C++/C# para o Zoom Video SDK (WPF/WinForms), sem nenhuma relação com agentes de IA, gateway de modelos ou execução de código; sem licença. |
| 30 | [tanchunsiong/zoom-webhook-signature-oauth-and-rest-api-development-sample-in-nodejs](https://github.com/tanchunsiong/zoom-webhook-signature-oauth-and-rest-api-development-sample-in-nodejs) | descartar | Amostra didática em Node.js de webhooks, OAuth e assinaturas do Zoom, sem mecanismo reaproveitável ao gateway/agentes Rust do zylos. |
| 31 | [tanchunsiong/zoom-webhook-signature-oauth-and-rest-api-development-sample-in-php](https://github.com/tanchunsiong/zoom-webhook-signature-oauth-and-rest-api-development-sample-in-php) | descartar | Amostra didática em PHP de Webhook/OAuth/REST do Zoom, sem biblioteca ou mecanismo genérico reaproveitável pelo zylos (que já cobre webhooks e ferramenta HTTP no F21/F28). |
| 32 | [tanchunsiong/zoom-webhook-signature-oauth-and-rest-api-development-sample-in-python](https://github.com/tanchunsiong/zoom-webhook-signature-oauth-and-rest-api-development-sample-in-python) | descartar | Amostra tutorial em Python/Flask de OAuth e webhook do Zoom, com mecanismos triviais (HMAC-SHA256 de validação, troca de tokens) que o plano já cobre de forma mais ampla; sem licença e sem nada reaproveitável ao Rust/zylos. |
| 33 | [tarekst/jar-explorer](https://github.com/tarekst/jar-explorer) | descartar | Conjunto de scripts bash para explorar JARs Java (javap/CFR/Vineflower) como plugin/skill do Claude; nada de Rust nem mecanismo aplicável ao zylos. |
| 34 | [tavily-ai/tavily-mcp](https://github.com/tavily-ai/tavily-mcp) | descartar | Servidor MCP de uma API de busca proprietária (Tavily), sem mecanismo reaproveitável que o plano já não cubra com mais profundidade |
| 35 | [tde6541/blue-collar-governance-plugin](https://github.com/tde6541/blue-collar-governance-plugin) | descartar | Kit de skills/engines em JavaScript puro com validação de input e renderização de relatórios de governança (doc-driven, sem infra executável real); mecanismos já cobertos pelo plano do zylos. |
| 36 | [teese999/dopamine](https://github.com/teese999/dopamine) | descartar | Plugin de entretenimento para Claude Code (abre YouTube Shorts/Reels/artigos em janela do navegador via hooks); Python de ~21 KB sem relação com agentes Rust do zylos e sem licença. |
| 37 | [tenfoldmarc/website-builder-setup](https://github.com/tenfoldmarc/website-builder-setup) | descartar | Sem código real: só um README e um SKILL.md de tutorial, zero bytes de código e sem licença. |
| 38 | [thecolliny/thank-you-claude](https://github.com/thecolliny/thank-you-claude) | descartar | É um plugin Python de apreço/agendamento para Claude Code (agradecimentos semanais e leitura de cota via navegador), sem nenhum mecanismo útil ao núcleo Rust do zylos. |
| 39 | [thedavidwhiteside/claude-code-tokenbudget](https://github.com/thedavidwhiteside/claude-code-tokenbudget) | descartar | Código real em Python, mas é só um plugin de hooks do Claude Code para cotas de token via JSON em disco; mecanismo simples, sem relação com as fases já cobertas pelo plano do zylos (16.7 cotas por tenant, 35.2 gasto contabilizado em código). |
| 40 | [thedavidwhiteside/claude-code-tokenmiser](https://github.com/thedavidwhiteside/claude-code-tokenmiser) | descartar | Código real mas pequeno (5 arquivos Python, ~14 KB): ganchos do Claude Code que contam tokens num ledger JSON e bloqueiam o prompt ao estourar cota — mecanismo que o plano já cobre com cotas por tenant e gasto aprovado em código. |
| 41 | [thedoublejay/please-optimize-my-claude](https://github.com/thedoublejay/please-optimize-my-claude) | descartar | Repositório sem nenhum código real: 22 arquivos, 0 bytes de código, apenas Markdown de skills/docs e configuração de CI; não há mecanismo reaproveitável. |
| 42 | [threemachines/i-ching](https://github.com/threemachines/i-ching) | descartar | Código Rust real e testado, mas de domínio alheio (adivinhação I Ching); os mecanismos que ele tem (servidor MCP stdio manual, embed de dados JSON, CLI) já são cobertos pelo plano com abordagens melhores. |
| 43 | [tj/commander.js](https://github.com/tj/commander.js) | descartar | Biblioteca JS madura de parsing de CLI; o zylos é Rust com clap, nada aqui cobre lacuna do plano. |
| 44 | [tmux/tmux](https://github.com/tmux/tmux) | descartar | C é um terminal multiplexador maduro e completo, sem mecanismo novo e reaproveitável para os agentes do zylos que o plano já não cubra melhor. |
| 45 | [todd-chamberlain/claude-channel-mattermost](https://github.com/todd-chamberlain/claude-channel-mattermost) | descartar | Canal MCP em TypeScript para Mattermost com pairing/allowlist; zylos já cobre canais e aprovação via chat, e é código fora do ecossistema Rust |
| 46 | [tomasvenkrbec/lazyline](https://github.com/tomasvenkrbec/lazyline) | descartar | Profiler de linha para código Python (CLI Typer + line_profiler), sem relação com agentes de IA, Rust ou qualquer área do plano do zylos. |
| 47 | [tomjwxf/protect-mcp-plugin](https://github.com/tomjwxf/protect-mcp-plugin) | descartar | Repositório sem nenhum código: só JSON de manifesto, Markdown e quatro SKILL.md de instruções; não há função, struct ou mecanismo executável para reaproveitar. |
| 48 | [ton-org/blueprint](https://github.com/ton-org/blueprint) | descartar | CLI em TypeScript para desenvolvimento de contratos TON (FunC), domínio e código sem relação com agentes de IA em Rust do zylos. |
| 49 | [test-mesh/testmesh](https://github.com/test-mesh/testmesh) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### soyukke/ccguard — garimpar

- Código: 87 arquivos, 95 KB; linguagens: zig 22 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de hook de pré-uso com decisão allow/deny/ask mais mensagem de negação anti-contorno se encaixa no laço de governança (F14.2/14.3) e no classificador determinístico de risco de comando (34.1). O pipeline de normalização e as classes de regras (segredos, exfiltração, prefixo) são um bom catálogo de padrões a portar para o egress do zylos. O código é Zig, então só o desenho e as listas de padrões migram, não a implementação.
- Já no plano: parcialmente: 14.3 (egress), 34.1 (classificador de risco por raio de explosão), 37.4 (modos de permissão); não cobre a mensagem de negação anti-contorno nem o catálogo de padrões de evasão

✓ Avaliador central que decide allow/deny/ask por ferramenta e emite JSON de hook PreToolUse para o Claude Code — `src/evaluator.zig` · `checkBashCommand`
✓ Pipeline de normalização anti-evasão: remove caracteres zero-width, ${IFS}, aspas, expansão de chaves, sentinela para metacaracteres dentro de aspas — `src/normalizer.zig` · `normalizeShellEvasion`
✓ Mensagem de negação projetada para impedir que o agente contorne o bloqueio com comandos equivalentes — `src/main.zig` · `deny_guidance`
✓ Subcomando CLI para testar se um comando seria bloqueado, mais setup do hook e log de negações — `src/main.zig` · `runCheck`
✓ Correspondência consciente de cadeia de shell: divide por &&/\|\|/;/$(/\| e ignora segmentos de comando com argumento seguro — `src/shell_analyzer.zig` · `containsPatternSafe`
✓ Detecção de exfiltração composta (encoding+rede, upload, segredo em pipe), instalação global, registry customizado, reverse shell e rm recursivo com whitelist de diretórios efêmeros — `src/evaluator.zig` · `containsCompoundInSegment`
✓ Classes de regras separadas por domínio (execução, rede, segredos, pacotes, infra, filesystem, ferramentas, injeção, prefix_deny) — `src/rules/prefix_deny.zig` · `all_prefix_deny`
✓ Detecção robusta de git push --force inclusive com opções globais (git -C, env wrapper) e de rm inseguro por alvo — `src/shell_analyzer.zig` · `isForcePushFlag`
✓ Matcher de caminhos sensíveis (.env, .ssh, chaves, .pem) com exceções para templates e chaves públicas — `src/path_matcher.zig` · `matchesSecretPattern`
✗ Testes de ataque extensivos (exfiltração, evasão de shell, bypass de cadeia, symlink, /proc, MCP tools, falsos positivos) — `src/tests/chain_bypass.zig` · `tests`

### steipete/macos-automator-mcp — garimpar

- Código: 582 arquivos, 28 KB; linguagens: ts 17 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de catálogo de scripts curados com kb_script_id e substituição tipada de placeholders pode inspirar o carregamento progressivo de skills (37.12) e a skill gerada de CLI (34.8); a detecção de erros de permissão do macOS é útil para o executor nativo Seatbelt (17.12). O servidor MCP em si não agrega, pois a F27A já cobre o núcleo compartilhado.
- Já no plano: F27.1/27.2 (servidor MCP e transporte stdio), 37.12 (skills com carregamento progressivo), 34.8 (skill gerada de CLI), 17.12 (sandbox macOS Seatbelt)

✓ Servidor MCP com transporte stdio que registra duas ferramentas: execute_script e get_scripting_tips — `src/registerTools.ts` · `registerTools`
✓ Executa scripts AppleScript/JXA delegando ao binário osascript com execFile, timeout e flags -s de formatação de saída, recusando plataformas não macOS — `src/ScriptExecutor.ts` · `ScriptExecutor`
✓ Handler da ferramenta resolve a origem do script (kb_script_id, conteúdo inline ou caminho) e detecta erros de permissão de Automatização/Acessibilidade por padrão regex — `src/executeScript.ts` · `executeScript`
✓ Substituição segura de placeholders ${inputData.*} e --MCP_INPUT/--MCP_ARG em uma única passada, escapando literais de string AppleScript e identificadores com palavras-chave reservadas — `src/placeholderSubstitutor.ts` · `substitutePlaceholders`
✓ Esquema Zod que garante exatamente uma origem de script (script_content, script_path ou kb_script_id) e valida timeout, modo de saída e idioma — `src/schemas.ts` · `ExecuteScriptInputSchema`
✓ Servidor McpServer do SDK oficial conectado via StdioServerTransport com inicialização lazy da base de conhecimento — `src/server.ts` · `McpServer`
✗ Base de conhecimento versionada em Markdown com centenas de receitas AppleScript/JXA catalogadas por categoria, indexada e pesquisável pelo servidor — `knowledge_base/03_jxa_core/ui_automation/jxa_ui_click.md` · `conditionallyInitializeKnowledgeBase`

### steipete/sweet-cookie — garimpar

- Código: 234 arquivos, 34 KB; linguagens: ts 37 arq., mjs 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (apenas packages/core/LICENSE, não mostrado); conferir antes de usar)
- Serve ao zylos: A mecânica de descoberta de perfis e bancos de cookies por SO, descriptografia do Chromium (v10/v11, DPAPI, Keychain, keyring Linux) e leitura do Firefox/Serve poderia ser reimplementada em Rust para o modo navegador do desktop do zylos, alimentando autenticação de agentes que usam o navegador do usuário (itens 32.14 e 35.9 do plano). O inline via extensão também serve como caminho para injeção de cookies no agente.
- Já no plano: não

✓ Lê cookies de navegadores via backends chrome, edge, firefox e safari, com fusão entre backends e filtro por URL/origem/nome — `packages/core/src/public.ts` · `getCookies`
✓ CLI que recebe domínio ou URL e opções de navegador/perfil/formato (json ou header) — `packages/core/src/cli.ts` · `parseCliArgs`
✓ Despacho por plataforma (darwin/linux/win32) para provedores específicos de cada SO — `packages/core/src/providers/chrome.ts` · `getCookiesFromChrome`
✓ No Linux, deriva chave AES-128-CBC do Safe Storage via keyring e trata prefixos v10 (senha 'peanuts') e v11 — `packages/core/src/providers/chromeSqliteLinux.ts` · `deriveAes128CbcKeyFromPassword`
✓ Define tipos de cookie com sameSite, expiração, fonte (navegador, perfil, store) e opções de leitura (perfis, includeExpired, timeoutMs) — `packages/core/src/types.ts` · `GetCookiesOptions`
✓ Monta valor de cabeçalho HTTP Cookie a partir dos cookies, com dedupe por nome e ordenação opcional — `packages/core/src/public.ts` · `toCookieHeader`
✓ Cobertura condicional por SO em vitest, excluindo provedores de macOS/Linux/Windows conforme a plataforma — `vitest.config.ts` · `coverageExclude`
✗ Exportação de cookies por extensão de navegador com popup — `apps/extension/src/cookie-export.ts` · `cookie-export.ts`

### steipete/sweetcookie — garimpar

- Código: 86 arquivos, 18 KB; linguagens: go 31 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência direta para o item 32.14 (navegador do desktop com cookies importados mediante consentimento): as tabelas de caminhos por navegador/SO, os esquemas de criptografia v10/v11/AES-GCM/DPAPI e a leitura de keyring servem de especificação para reimplementar em Rust dentro do sandbox/cofre do zylos. O cuidado com consentimento e mascaramento de segredos casa com o egress e o vault por tenant (F16.5).
- Já no plano: 32.14 (parcialmente); sem fase dedicada a extração de cookies

✓ Lê cookies de ~12 navegadores da família Chromium, Firefox e variantes, e Safari, por perfil, roteando por tipo de navegador — `browser.go` · `readFromBrowser`
✓ Descriptografa cookies Chromium legados em AES-CBC com chave PBKDF2 derivada do sal 'saltysalt' e trata prefixos v10/v11 e padding PKCS7 — `chromium_crypto.go` · `chromiumDecryptAESCBC`
✓ Descriptografa cookies modernos AES-256-GCM com nonce de 12 bytes e strip de hash para metaVersion >= 24 — `chromium_crypto.go` · `chromiumDecryptAES256GCM`
✓ No macOS lê a senha do safe storage direto do keychain via binário 'security' com timeout — `chromium_decryptor_darwin.go` · `macosReadKeychainPassword`
✓ No Linux escolhe backend de keyring (gnome/kwallet/basic) pelo ambiente XDG/KDE e lê via secret-tool ou kwallet-query — `chromium_decryptor_linux.go` · `linuxChromiumSafeStoragePassword`
✓ No Windows extrai a master key do 'Local State' (os_crypt.encrypted_key, base64 + DPAPI) e desprotege via CryptUnprotectData — `chromium_decryptor_windows.go` · `chromiumWindowsMasterKey`
✓ Resolve os diretórios de perfil por navegador e SO, incluindo variantes snap e XDG_CONFIG_HOME — `chromium_paths_linux.go` · `chromiumUserDataDirs`
✗ Filtra cookies por origem e desduplica resultados como parte da API pública — `filter.go` · `filter_test.go cobre filter.go; leitura por origins em readFromBrowser via requestOrigin`

### steipete/sweetlink — garimpar

- Código: 576 arquivos, 137 KB; linguagens: ts 80 arq., js 3 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O protocolo de sessão autenticada navegador↔daemon (tokens HMAC com escopo e TTL, heartbeat, buffer de console) e o executor in-página com screenshots/hooks são aproveitáveis como referência para a ferramenta de navegador do agente e para os itens 32.13/32.14 (terminais vivos e navegador com cookies importados). A descoberta pontuada de seletores alimenta ações de leitura/aprendizado em sites (34.6).
- Já no plano: parcial: 32.13, 32.14, 34.6; sem cobertura do protocolo de token/heartbeat de sessão de navegador

✓ Token HMAC-SHA256 próprio com escopo (session/cli), expiração e comparação timing-safe, sem dependência de lib JWT — `src/shared/index.ts` · `signSweetLinkToken`
✓ Daemon Node com HTTPS local (cert gerado) e WebSocket em /bridge, detecção de instância já rodando via /healthz e shutdown por SIGINT/SIGTERM — `daemon/src/server.ts` · `runDaemon`
✓ Estado do daemon mantém sessões com heartbeat, buffer de eventos de console e comandos pendentes com timeout, expirando sessões velhas — `daemon/src/server.ts` · `SweetLinkState`
✓ Executor no navegador roda comandos runScript/getDom/navigate/screenshot/discoverSelectors com captura de console e sanitização do resultado — `src/runtime/browser/commands/index.ts` · `createCommandExecutor`
✓ runScript injeta módulo ESM via Blob URL com função run(window, document, console) e restaura console interceptado — `src/runtime/browser/commands/index.ts` · `runScriptCommand`
✓ Screenshot com fallback html2canvas → dom-to-image e hooks pré-captura (scrollIntoView, waitForSelector, waitForIdle) — `src/runtime/browser/screenshot/index.ts` · `createScreenshotHooks`
✓ Descoberta de seletores pontuados (data-target, id, aria, role, testid) retornada como candidatos estruturados — `src/runtime/browser/commands/index.ts` · `runSelectorDiscoveryCommand`
✓ CLI lista sessões ativas com estado do socket, heartbeat e contagens de console/pendências, em tabela ou JSON — `src/index.ts` · `fetchSessionSummaries`

### tarinagarwal/task-pilot — garimpar

- Código: 90 arquivos, 121 KB; linguagens: ts 27 arq., py 14 arq., js 4 arq., sh 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (só clawd-cursor/LICENSE em subpasta; computer-use-preview carrega cabeçalho Apache 2.0 do Google) — risco de licenciamento se assimilar código)
- Serve ao zylos: O padrão de pipeline em camadas (roteador determinístico de ações por acessibilidade antes de gastar tokens de visão) e a poda de screenshots no histórico do modelo poderiam inspirar itens tipo F39 para o cockpit/desktop do zylos (navegador com cookies já coberto em 32.14, mas não o controle nativo por árvore de acessibilidade). O doctor de detecção de provedores concorre com 28.5 e é inferior ao que o plano já desenha. É TypeScript/Python, então valeria como referência de desenho, não como código assimilável em Rust.
- Já no plano: parcialmente: navegador do desktop com cookies (32.14, F19.G), diagnóstico de provedores (28.5, 27.14) e cartões de aprovação (F15/35.3) já cobrem parte; controle nativo de SO via acessibilidade e pipeline sem-LLM-antes-de-visão não estão no plano

✓ Orquestrador de tarefas em camadas: primeiro parser local por regex e ActionRouter sem LLM (acessibilidade + desktop nativo), com fallback para cérebro de visão (Anthropic ComputerUse ou Gemini) apenas quando o roteador não resolve; teto de 15 passos e guarda de concorrência atômica — `clawd-cursor/src/agent.ts` · `ActionRouter`
✓ Camada de segurança com SafetyTier importada e instanciada como SafetyLayer no agente, separando decisões de confirmação da lógica de execução — `clawd-cursor/src/agent.ts` · `SafetyLayer`
✓ Servidor REST de controle do agente com rotas /task, /status, /confirm, /abort, /screenshot e /health, incluindo favoritos persistidos em JSON local — `clawd-cursor/src/server.ts` · `createServer`
✓ Agente de navegador sobre Gemini Computer Use com funções pré-definidas (click_at, type_text_at, scroll_document etc.) e handle_action que desnormaliza coordenadas antes de executar cada ação — `computer-use-preview/agent.py` · `BrowserAgent`
✓ Sessão WebSocket que serve o agente a um frontend Electron, transmitindo reasoning, ações e screenshots em base64 a cada iteração, com poda do histórico para manter só as 3 screenshots recentes — `computer-use-preview/server.py` · `AgentSession`
✓ Modo desktop delega a um agente externo via REST (ClawdBridge), faz polling de status, transmite frames ao vivo e auto-aprova quando o agente entra em waiting_confirm — antipadrão de aprovação relevante como contraexemplo — `computer-use-preview/server.py` · `_run_desktop_agent`
✓ Memória de sessão com rastreio de apps abertos, foco, histórico de ações (últimas 100) e preferências, com backend Firestore e fallback para memória local — `computer-use-preview/memory.py` · `SessionMemory`
✓ Doctor de configuração que detecta provedores e monta um pipeline de modelos por camada (texto/visão), reconfigurando o cérebro para Ollama quando não há chave de nuvem — `clawd-cursor/src/agent.ts` · `loadPipelineConfig`

### thettwe/nyann — garimpar

- Código: 716 arquivos, 115 KB; linguagens: sh 180 arq., py 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de padrões de engenharia que o plano zylos ainda não detalhou como código: binding de integridade preview→execute por SHA-256 canônico (como o item 34.4 'portão diferencial' mas para planos), boot-record com snapshots pré-mutação para undo/checkpoint (relacionado ao 37.5), e harness de evals determinísticos por fixture (alinhado ao 22.6/26.7). Nada disso é diretamente plugável — é bash, não Rust, e cobre scaffold de repo, não execução de agentes.
- Já no plano: Parcialmente: 37.5 (checkpoints/undo), 34.4 (portão diferencial), 34.2 (testes de regressão com fixtures), 22.6/evals; mecanismo de boot-record por si só não está no plano

✓ Lib compartilhada com helpers de log, checagem de pré-requisitos, travessia de caminhos com defesa contra path traversal e symlinks intermediários, locks portáteis via mkdir atômico e sanitização de células Markdown (escape de &, \|, comentários HTML) para geração de CLAUDE.md — `bin/_lib.sh` · `nyann::path_under_target`
✓ Executor de planos ActionPlan em JSON que valida SHA-256 canônico do plano (via jq -Sc) antes de executar, fechando janela TOCTOU entre preview e execução, e recusa planos com entradas remote[] sem dispatcher — `bin/bootstrap.sh` · `nyann::br_init`
✓ Sistema de registro pré-mutação que faz snapshot de arquivos (bytes + sha256) antes de cada escrita, grava manifest.json e actions.jsonl para permitir undo completo, com recusa de caminhos com '..' ou symlinks — `bin/boot-record.sh` · `nyann::br_snapshot`
✓ Script de undo que consome os boot records para reverter operações de bootstrap — `bin/undo-bootstrap.sh` · `undo-bootstrap`
✓ Merger de .pre-commit-config.yaml em Python que só adiciona entradas novas (usuário vence), com chave de merge por URL de repo ou por IDs de hooks locais, e fallback gracioso se PyYAML faltar — `bin/_precommit-merge.py` · `repo_key`
✓ Harness de evals determinísticos com dois níveis: cenários de qualidade de saída que rodam bootstrap contra fixtures e checam asserts de arquivo; e trigger_cases que só são impressos como spec para um harness futuro — `evals/run.sh` · `run_scenario`
✓ Analisador de uso do CLAUDE.md que mede densidade de referência por seção, recomenda remove/compress de seções pouco usadas, detecta comandos frequentes ausentes e orçamento de bytes (~3072) — `bin/analyze-claudemd-usage.sh` · `section_analysis`
✓ Biblioteca com ~30 perfis JSON por stack (rust-cli, go-service, terraform-monorepo etc.) que orientam detecção de stack, geração de hooks e roteamento de docs, com schema JSON de validação — `profiles/_schema.json` · `schemaVersion`
✓ Instalador de team-source que grava remote de perfis de time em config.json, validando nome, git ref (sem '-' inicial para evitar option-injection) e URL (bloqueia ext::), com upsert idempotente via lock — `bin/add-team-source.sh` · `nyann::valid_git_url`

### sivajyothipamarthy/prompt-enhancer-pack — descartar

- Código: 15 arquivos, 1 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de instalação copia SKILL.md de cada pasta em skills/ para ~/.claude/skills, detectando instalação nova ou atualização — `install.sh` · `skill_dir`
✓ Instalação exige que o diretório ~/.claude exista e aborta com exit 1 caso contrário — `install.sh` · `SCRIPT_DIR`
✓ Instalador define permissão 644 nos SKILL.md copiados — `install.sh` · `mkdir`
✓ Desinstalador percorre lista fixa dos quatro skills (enhance, enhance-code, enhance-writing, enhance-for) e remove com rm -rf protegido por ${DEST:?} — `uninstall.sh` · `rm`
✓ O repositório não tem nenhum arquivo Rust; só 2 arquivos .sh e documentos Markdown como skills — `README.md` · `SKILL.md`
✗ Skills são arquivos de prompt/documentação (SKILL.md por pasta), não código executável — `skills/enhance/SKILL.md` · `SKILL.md`

### skobak/pix — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório inteiro tem 3 arquivos, todos metadados/documentação, sem nenhum arquivo de código em nenhuma linguagem — `README.md` · `(nenhum símbolo — nenhum código no trecho)`
✗ Contém apenas um manifesto de plugin do Claude em JSON, não código executável — `.claude-plugin/plugin.json` · `plugin.json (JSON de metadados, sem funções)`
✗ Único conteúdo funcional é um arquivo de skill em Markdown, sem implementação — `skills/pix/SKILL.md` · `(nenhum símbolo — apenas documentação)`

### smol-ai/godmode — descartar

- Código: 130 arquivos, 27 KB; linguagens: js 33 arq., ts 18 arq., tsx 14 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Envia o prompt preenchendo o input e clicando submit via executeJavaScript em uma BrowserWindow oculta, e faz polling do innerHTML a cada 300 ms até a resposta parar de mudar — `src/main/apify.ts` · `streamChatResponse`
✓ Catálogo de ~20 provedores que são essencialmente seletores de URL e snippets de scraping de UI web (ChatGPT, Bard, Bing, Poe, HuggingChat etc.) — `src/lib/constants.ts` · `allProviders`
✓ Interface de provedor define automação de UI web por strings de código JS para localizar input, setar valor, clicar e extrair resposta — `src/lib/types.ts` · `ProviderInterface`
✓ Janela Electron com webviewTag e nodeIntegration que espelha sites de chat em painéis lado a lado, com zoom/cookie/copy-paste — `src/components/pane.tsx` · `Pane`
✓ Processo main é boilerplate de Electron: IPC de store, atalho global, login no boot, single instance lock e auto-updater — `src/main/main.ts` · `createWindow`
✓ Renderer é shell React trivial com roteamento para um Layout — `src/renderer/App.tsx` · `App`
✓ Manipulação de atalhos de teclado por plataforma (mac/win/linux) para quick-open do app — `src/lib/utils.ts` · `isValidShortcut`

### solana-labs/solana-program-library — descartar

- Código: 705 arquivos, 21 KB; linguagens: rs 198 arq., ts 83 arq., sh 24 arq., js 5 arq., py 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Programa on-chain de governança da Solana com entrypoint, instruction, processor e state típicos de programa BPF — `governance/program/src/lib.rs` · `PROGRAM_AUTHORITY_SEED`
✓ Implementação de árvore de Merkle concorrente otimizada para Solana com changelog e provas — `libraries/concurrent-merkle-tree/src/lib.rs` · `concurrent_merkle_tree`
✓ Implementação off-chain de Merkle tree com recompute de raiz e geração de provas — `libraries/merkle-tree-reference/src/lib.rs` · `MerkleTree`
✓ Banco de testes de programas Solana usando solana-program-test com transações e contas — `governance/test-sdk/src/lib.rs` · `ProgramTestBench`
✓ Programa on-chain de binary option com processor e validação — `binary-option/program/src/lib.rs` · `declare_id`
✓ SDK TypeScript gerado do programa de account-compression (instruções, contas, eventos) — `account-compression/sdk/src/index.ts` · `SPL_ACCOUNT_COMPRESSION_PROGRAM_ID`
✓ Programa de math com aritmética verificada em unsigned integers — `libraries/math-example/src/lib.rs` · `checked_ceil_div`

### sonatype/sonatype-guide-claude-plugin — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém arquivos de código; linguagens em bytes de código nenhuma e trechos centrais ausentes — `README.md` · `sonatype-guide`
✓ Skill documental do Claude Code, conteúdo instrucional em Markdown — `skills/sonatype-guide/SKILL.md` · `sonatype-guide`
✗ Manifesto de plugin do Claude Code, apenas metadados declarativos — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração de servidor MCP declarativa, sem implementação — `.mcp.json` · `mcpServers`
✗ Referência documental sobre PURLs/ecossistemas, sem lógica — `skills/sonatype-guide/references/purl-ecosystems.md` · `purl-ecosystems`

### sourcegraph-community/sourcegraph-claudecode-plugin — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório só tem 12 arquivos de documentação/configuração, com zero bytes de código em qualquer linguagem — `README.md` · `README`
✗ Manifesto de marketplace do plugin, apenas metadados JSON, sem lógica — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Configuração de servidor MCP declarada como JSON, não implementada no repo — `.mcp.json` · `.mcp.json`
✗ Skill de busca no Sourcegraph definida só por instruções em Markdown — `skills/searching-sourcegraph/SKILL.md` · `SKILL.md`
✗ Padrões de consulta do Sourcegraph documentados em Markdown, sem parser ou executor — `skills/searching-sourcegraph/query-patterns.md` · `query-patterns.md`
✗ Workflows de uso são receitas textuais, não automações — `skills/searching-sourcegraph/workflows/code-review.md` · `code-review.md`

### soxoj/maigret — descartar

- Código: 233 arquivos, 142 KB; linguagens: py 34 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de verificação assíncrono que testa a existência de perfis de usuário em centenas de sites com múltiplos checkers (aiohttp, curl_cffi, resolução DNS) e normaliza esquemas de proxy por transporte — `maigret/checking.py` · `SimpleAiohttpChecker`
✓ Catálogo de ativações específicas por site que cunha tokens de sessão (guest token do Twitter, JWT do Vimeo, assinatura OnlyFans, cookies de visitante do Weibo) e persiste cache com permissão 0600 — `maigret/activation.py` · `ParsingActivator`
✓ Interface web Flask com streaming SSE do progresso de varredura, rastreio de jobs em memória e proteção CSRF — `maigret/web/app.py` · `StreamNotify`
✓ Análise de resultados via API OpenAI-compatível com streaming de tokens e spinner de terminal — `maigret/ai.py` · `get_ai_analysis`
✓ Auto-atualização do banco de sites com verificação de SHA-256, compatibilidade de versão e gravação atômica via os.replace — `maigret/db_updater.py` · `_download_and_verify`
✓ CLI de entrada que captura Ctrl+C para gerar relatório parcial em vez de abortar — `maigret/__main__.py` · `main`
✗ Permutação de nomes de usuário para buscas recursivas — `maigret/permute via search_multiple_usernames em maigret/web/app.py` · `Permute`

### spritecook/spritecook-claude-plugin — descartar

- Código: 25 arquivos, 11 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script offline que compara cortes de alfa binário (0-255) em sprites PNG e gera folha de comparação e relatório JSON, sem chamadas de rede — `skills/spritecook-polish-sprites/scripts/compare_alpha.py` · `compare`
✓ Valida processamento apenas de binary_alpha_v1 e rejeita outros algoritmos como tileset_color_tolerance_v1 — `skills/spritecook-polish-sprites/scripts/compare_alpha.py` · `apply_cutoff`
✓ Valida layout de spritesheet horizontal (frame_count, frame_width, frame_height) contra as dimensões da imagem — `skills/spritecook-polish-sprites/scripts/compare_alpha.py` · `validate_layout`
✓ Deliberadamente omite URLs assinadas e caminhos locais do relatório para não vazar segredos — `skills/spritecook-polish-sprites/scripts/compare_alpha.py` · `main`
✓ Testes unitários cobrem fronteira inclusiva do corte, preservação de RGB, spritesheet de animação e rejeição de sobrescrita de diretório — `skills/spritecook-polish-sprites/scripts/test_compare_alpha.py` · `AlphaComparisonTests`
✗ Restante do repositório é só markdown de skills (SKILL.md), YAML de agentes e metadados de marketplace, sem código — `skills/spritecook-generate-sprites/SKILL.md` · `SKILL.md`

### spyrae/gemini-plugin-cc — descartar

- Código: 37 arquivos, 25 KB; linguagens: mjs 14 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada essencialmente novo: a delegação a CLI externa (Claude Code, Codex, agentes ACP) já é o item 27.8-27.14, o gate de revisão externa é análogo ao 37.17/32.3, e o rastreio de jobs de fundo com cancelamento é o 37.14. Só seria útil como referência menor de reconciliação de processos órfãos.
- Já no plano: F27 (27.8-27.14 delegação a agentes externos), 37.14 (trabalho em segundo plano), 37.17 (revisão de código sob pedido), 32.3 (juiz de objetivo por evidência)

✓ CLI com subcomandos setup/review/adversarial-review/task/status/result/cancel que orquestra o binário externo `gemini` — `plugins/gemini/scripts/gemini-companion.mjs` · `handleTask`
✓ Wrapper que roda `gemini -p` não-interativo, com sandbox (-s) ou auto-aprovação (-y), e modo de fundo com log em arquivo — `plugins/gemini/scripts/lib/gemini.mjs` · `runGeminiBackground`
✓ Controle de ciclo de vida de jobs (criar, iniciar, completar, falhar, cancelar) persistido em JSON, com PID para cancelar processo — `plugins/gemini/scripts/lib/job-control.mjs` · `cancelJob`
✓ Reconciliação de jobs órfãos: verifica se o processo ainda vive (sinal 0) e marca concluído/falhado lendo o log — `plugins/gemini/scripts/lib/job-control.mjs` · `reconcileJobs`
✓ Hook de Stop que manda a última mensagem do assistente para revisão externa e bloqueia a parada com exit 2 se o veredito contém 'BLOCK:' — `plugins/gemini/scripts/stop-review-gate-hook.mjs` · `stop-review-gate`
✓ Coleta de contexto git (branch, diff staged/unstaged/untracked, commits recentes) para montar prompt de revisão — `plugins/gemini/scripts/lib/git.mjs` · `buildGitContext`
✓ Hook de ciclo de sessão que grava SESSION_ID em CLAUDE_ENV_FILE e marca jobs em execução como falhados ao encerrar — `plugins/gemini/scripts/session-lifecycle-hook.mjs` · `handleEnd`
✓ Prompt pode chegar a 200KB e é truncado antes de virar argumento de CLI — `plugins/gemini/scripts/lib/gemini.mjs` · `preparePrompt`

### stackql/stackql-skills — descartar

- Código: 17 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Não há nenhum arquivo de código fonte; a árvore contém apenas SKILL.md, JSON de plugin e LICENSE — `README.md` · `SKILL.md`
✓ Skills são documentos de instrução para o Claude usar o stackql (ex.: auth-setup, install-stackql, query), não implementações executáveis — `skills/query/SKILL.md` · `query`
✗ O repositório é empacotado como plugin do Claude Code via marketplace.json, formato próprio do Claude, não do zylos — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ 0 bytes de código em qualquer linguagem segundo o resumo; 17 arquivos, todos documentação/configuração — `.claude/settings.json` · `settings.json`

### stayce/streamshortcut-cloudflare — descartar

- Código: 15 arquivos, 23 KB; linguagens: ts 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um adaptador específico do Shortcut em TypeScript, sem mecanismo genérico; o equivalente no zylos já é ferramenta HTTP/OpenAPI (28.7–28.8) e servidor MCP próprio (27A)
- Já no plano: 27.1–27.5 (servidor MCP completo), 28.7–28.8 (ferramenta HTTP e importação OpenAPI)

✓ Cria um servidor MCP com um único tool 'shortcut' que despacha 8 ações (search, get, update, comment, create, epic, api, help) via zod e @modelcontextprotocol/sdk — `src/index.ts` · `createServer`
✓ Expõe o transporte MCP por HTTP streamable num Cloudflare Worker, exigindo o token do usuário no header X-Shortcut-Token ou Authorization Bearer, com 401 e WWW-Authenticate quando ausente — `src/index.ts` · `fetch`
✓ Resolve nomes de estados de workflow para IDs por correspondência exata, parcial e apelidos (done, in progress, ready) — `src/client.ts` · `resolveState`
✓ Converte entradas de ID variadas (número, sc-704, URL de story ou epic) em ID numérico — `src/client.ts` · `resolveId`
✓ Despachante de ações com validação de parâmetros obrigatórios e erro devolvido como isError no resultado MCP — `src/handlers.ts` · `handleAction`
✓ Ação 'api' permite chamada REST crua arbitrária (método e path quaisquer) contra a API do Shortcut — `src/handlers.ts` · `handleApi`
✓ Esquema zod único com ação enum e campos opcionais descreve o tool inteiro — `src/types.ts` · `ShortcutParams`
✗ Cliente REST do Shortcut com tratamento de 429 (rate limit) e normalização de resposta vazia/JSON — `src/client.ts` · `ShortcutClient.request`

### stevysmith/santa-claude — descartar

- Código: 13 arquivos, 3 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script bash que imprime arte ASCII e mensagem de boas-vindas festivas, com quadros de neve e sleep — `scripts/festive-welcome.sh` · `SANTA_HAT`
✓ Script bash de statusline que alterna quadros de animação do Papai Noel e mensagens conforme o tempo — `scripts/statusline.sh` · `FRAME_IDX`
✓ Definição de hooks do plugin para o Claude Code (arquivo de configuração, sem lógica no trecho) — `hooks/hooks.json` · `hooks`
✓ Repositório tem só 13 arquivos, ~3 KB, com 2 scripts sh; resto é Markdown, GIF e LICENSE — `README.md` · `README`
✗ Arquivo de comandos do plugin em Markdown (não é código executável) — `commands/santa.md` · `santa`
✗ Manifesto do plugin do Claude Code na raiz do plugin — `.claude-plugin/plugin.json` · `plugin`

### stuk88/mac-notes-mcp — descartar

- Código: 27 arquivos, 22 KB; linguagens: ts 6 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Registra sete ferramentas MCP (listar contas/pastas/notas, buscar, ler, criar, anexar, atualizar) num servidor stdio usando o SDK oficial — `src/index.ts` · `McpServer`
✓ Executa JXA via osascript, embrulhando o script em JSON com {ok,value\|error} e traduzindo erros do AppleScript em códigos tipados — `src/jxa.ts` · `runJxa`
✓ Operações de notas resolvidas por scripts JXA inline com helpers compartilhados (resolveFolder, noteMeta) para contas, pastas e busca por nome/corpo — `src/notes.ts` · `searchNotes`
✓ Conversão texto↔HTML (escapar entidades, quebrar em <div>, decodificar entidades numéricas) para o corpo das notas — `src/html.ts` · `htmlToText`
✓ Operações destrutivas (criar pasta, apagar pasta/nota) ficam em helpers de teste, de propósito fora da superfície de ferramentas do LLM — `src/test-helpers.ts` · `deleteNote`
✓ Instalador bash registra o servidor no Claude Code e no OpenCode e ainda empurra um wizard de memória de terceiros (memoreal) — `install.sh` · `MEMOREAL_SETUP_CMD`
✓ Testes de integração e e2e reais sobre o JXA e o instalador — `test/integration.test.ts` · `createFolder`

### subinium/claude-code-achievements — descartar

- Código: 34 arquivos, 45 KB; linguagens: sh 5 arq., js 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook PostToolUse lê JSON do stdin e desbloqueia conquistas conforme a ferramenta usada (Write, Bash, Task, mcp__*) — `hooks/track-achievement.sh` · `check_achievements`
✓ Estado persistido em JSON no diretório home com leitura/escrita via jq — `hooks/track-achievement.sh` · `unlock_achievement`
✓ Contador de iterações de loop autônomo que desbloqueia conquista ao atingir 100 — `hooks/track-stop.sh` · `ralph_iterations`
✓ Instalador que copia arquivos do plugin e registra hooks em settings.json — `bin/install.js` · `install`
✓ TUI de configuração em terminal com estados e edição de opções — `bin/config.js` · `ConfigUI`
✓ Notificações de sistema por plataforma (osascript, notify-send, PowerShell) — `scripts/show-notification.sh` · `show_system_notification`
✓ Exibição de progresso/conquistas com barra e categorias lidas de achievements.json — `scripts/show-achievements.sh` · `show_all`

### sudarshanchaudhari/privacypilot — descartar

- Código: 28 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É um pacote de prompts Markdown para gerar políticas de privacidade, sem motor, gateway, sandbox ou mecanismo reaproveitável pelo zylos.
- Já no plano: não

✓ A árvore contém apenas .md, .json, .yml e um template HTML; o resumo declara 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' — `README.md` · `README`
✓ Agentes são definições em Markdown para ler manifestos e verificar políticas, não código — `agents/policy-verifier.md` · `policy-verifier`
✓ Comandos são documentos de prompt (auditoria, segurança de dados, geração), não ferramentas implementadas — `commands/audit.md` · `audit`
✗ Skills são apenas instruções em Markdown (ex.: conformidade GDPR, regras de divulgação de SDK), sem implementação executável — `skills/gdpr-compliance/SKILL.md` · `SKILL`
✗ O artefato de saída é um documento HTML estático de política de privacidade gerado a partir de templates, não um serviço — `templates/privacy-policy-template.html` · `privacy-policy-template`
✗ Empacotado como plugin do Claude (marketplace/plugin.json), voltado a gerar páginas de política de privacidade no GitHub Pages — `.claude-plugin/plugin.json` · `plugin`

### sudarshanchaudhari/privacypilot-claude-plugin-privacy-policy — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Página estática única de index, sem lógica aproveitável — `index.html` · `index.html`
✗ A árvore contém apenas Markdown, configs de CI e HTML; nenhuma linguagem de programação aparece nos bytes de código — `README.md` · `README`
✗ O núcleo do repositório é um documento de política de privacidade, não uma implementação — `PRIVACY_POLICY.md` · `PRIVACY_POLICY.md`
✗ Workflow de release automático via semantic-release, sem código Rust ou outro — `.github/workflows/release.yml` · `release.yml`
✗ Config de dependabot para manutenção de dependências — `.github/dependabot.yml` · `dependabot.yml`
✗ Config do renovate, outra ferramenta de atualização de dependências — `renovate.json` · `renovate.json`
✗ Diretrizes de segurança em documento, sem mecanismo implementado — `SECURITY.md` · `SECURITY.md`

### supabase/cli — descartar

- Código: 8293 arquivos, 74 KB; linguagens: ts 1420 arq., js 3 arq., mjs 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada como código: é TypeScript/Effect para provisionar projetos Supabase. Como inspiração de design, só o orquestrador de ciclo de vida com composição validada dialoga vagamente com o F20 (daemon/supervisor), mas o plano já cobre isso.
- Já no plano: não

✓ Orquestrador de ciclo de vida de serviços em pilha local: start/stop/restart/destroy por instância, com composição declarativa de membros e dependências validada (ciclos, bindings duplicados) e acordo de tráfego que acorda serviço parado — `packages/stack/src/Orchestrator.ts` · `OrchestratorError`
✓ Função de validação de composição rejeita membro duplicado, dependência para instância não registrada, binding de output/input desconhecido e ciclo de dependências — `packages/stack/src/Orchestrator.ts` · `validateComposition`
✓ Cliente de pilha exporta API de promessas (create/open/discover/find) que descobre pilhas salvas no stateRoot e abre sem lançar serviços — `packages/stack/src/index.ts` · `discover`
✓ Configuração do CLI com esquemas Effect anotados (defaults, descrições, tags), incluindo bloco de auth do GoTrue local com chaves secretas — `packages/config/src/core/lib/cli-config/auth/index.ts` · `auth`
✓ Conversão bidirecional entre config TOML e JSONC do CLI, com registro de comentários movidos — `packages/config/src/convert/index.ts` · `convertCliConfigTomlToJsonc`
✓ Pipeline de CI para testes instáveis com subcomandos plan\|run\|collect\|report\|comment, executando iterações via turbo e publicando relatório em PR — `.github/scripts/flaky-check/cli.ts` · `runCommand`
✓ Despacho de processos: o binário decide entre host process e native process antes de importar o CLI de fato — `apps/cli/src/main.ts` · `runHostProcessIfDispatched`
✗ E2E gravado com fixtures JSON de requisições/respostas HTTP por verbo e rota da API v1 e do Docker — `apps/cli-e2e/fixtures/recorded/GET_v1_projects/default.response.json` · `runHostProcessIfDispatched`

### sylinko/everywhere — descartar

- Código: 2665 arquivos, 27 KB; linguagens: cs 1220 arq., py 11 arq., h 11 arq., sh 5 arq., mjs 4 arq.; licença detectada: AGPL (modelo: AGPL-3.0 (com LICENSE-COMMERCIAL.md))
- Serve ao zylos: nada
- Já no plano: não

✓ Automação de elementos visuais multiplataforma com cursor/enumerador sobre acessibilidade nativa — `src/Everywhere.Automation/IVisualElementCursor.cs` · `IVisualElementCursor`
✓ Contexto visual que retém alvos por turno de conversa com política de expiração — `src/Everywhere.Automation/VisualContext.cs` · `VisualContext`
✓ Backend que consulta elementos da plataforma via resolução topológica — `src/Everywhere.Automation/IVisualElementBackend.cs` · `IVisualElementBackend`
✓ Captura de bitmap de elemento visual com limite de dimensão — `src/Everywhere.Automation/IVisualElementCapture.cs` · `IVisualElementCapture`
✓ Skills como descritores e provedores de prompt — `src/Everywhere.Abstractions/Skills/SkillDescriptor.cs` · `SkillDescriptor`
✓ Especificação de aprovação de ferramenta apenas como documento, sem código no trecho — `docs/ToolApproval/Specification.md` · `ToolApproval`
✗ Abstração de catálogo de modelos/provedores (definição, preços, especializações) — `src/Everywhere.Abstractions/AI/ModelDefinition.cs` · `IModelDefinition`
✗ Patches MonoMod em bibliotecas de terceiros (Avalonia, OllamaSharp, OpenAI) — `patches/Everywhere.Patches.Avalonia.Win32/patch_WindowImpl.cs` · `WeaveAssembliesTask`

### t2o2/claude-code-ui — descartar

- Código: 55 arquivos, 32 KB; linguagens: ts 21 arq., tsx 6 arq., sh 5 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada diretamente: é TypeScript específico do formato de logs do Claude Code, apenas monitora sessões existentes sem executar nada. A ideia de detectar estado de sessão (aguardando aprovação, trabalhando) por hooks/arquivos de sinal é conceito que o zylos já cobre nativamente, pois controla as próprias execuções.
- Já no plano: sim: F20 (daemon/supervisor), 37.14 (trabalho em segundo plano visível), 32.10 (painel de agentes paralelos), 35.5 (check-ins proativos) e F23 (cockpit) cobrem o que ele faz

✓ CLI observadora que vigia logs JSONL de sessões do Claude Code em ~/.claude/projects e imprime estados (working/waiting/approval/idle) no terminal — `packages/daemon/src/cli.ts` · `SessionWatcher`
✓ Watcher emite eventos de sessão (created/updated/deleted) com debounce sobre os arquivos JSONL — `packages/daemon/src/cli.ts` · `logSessionEvent`
✓ Servidor de streams duráveis que publica o estado das sessões (insert/update/delete) num stream /sessions na porta 4450 — `packages/daemon/src/server.ts` · `StreamServer`
✓ Publicação de sessão inclui resumo e objetivo gerados por IA e info de PR do GitHub via polling de branch — `packages/daemon/src/server.ts` · `publishSession`
✓ Extração de saída recente das entradas de log, formatando tool_use (Read, Edit, Write, Bash, Grep, Task) para exibição — `packages/daemon/src/server.ts` · `extractRecentOutput`
✓ Hooks de shell instalados no settings.json do Claude Code (UserPromptSubmit, PermissionRequest, Stop, SessionEnd) para detectar estado da sessão via arquivos de sinal — `packages/daemon/scripts/setup-hooks.sh` · `USER_PROMPT_HOOK`
✓ Leitura de info de git por diretório (remote origin, branch via .git/HEAD) com cache de TTL de 60s — `packages/daemon/src/git.ts` · `getGitInfoCached`
✓ UI web em React/TanStack Router que agrupa sessões por repositório com pontuação de atividade, usando dados de mock em mockSessions.ts — `packages/ui/src/routes/index.tsx` · `IndexPage`

### tanchunsiong/videosdk-linux-gtk-quickstart — descartar

- Código: 21 arquivos, 28 KB; linguagens: cpp 6 arq., h 5 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Assina frames YUV420 brutos do pipe de vídeo do Zoom Video SDK e repassa ao renderizador — `src/RemoteVideoRawDataHandler.cpp` · `RemoteVideoRawDataHandler::onRawDataFrameReceived`
✓ Converte YUV420 para RGB24 com coeficientes BT.601 em CPU — `src/VideoRenderer.cpp` · `VideoRenderer::UpdateVideoTexture`
✓ Renderiza o buffer RGB numa superfície Cairo embutida num DrawingArea do gtkmm — `src/VideoRenderer.cpp` · `VideoRenderer::on_draw`
✓ Redesenha via idle do Glib para voltar à thread principal do GTK — `src/VideoRenderer.cpp` · `VideoRenderer::RenderVideoFrame`
✓ Cria renderer SDL2 embutido em widget GTK (contexto SDL só destruído, não usado para desenhar) — `src/VideoRenderer.cpp` · `VideoRenderer::CreateEmbeddedRenderer`
✓ Gerencia assinatura/resubscrição de vídeo por usuário com mudança de resolução — `src/VideoDisplayBridge.cpp` · `VideoDisplayBridge::ChangeResolution`
✓ Preview de câmera local via video helper do SDK — `src/PreviewVideoHandler.cpp` · `PreviewVideoHandler::StartPreview`
✓ Subscreve compartilhamento de tela de usuário a 720P via share pipe — `src/VideoDisplayBridge.cpp` · `VideoDisplayBridge::VideoDisplayBridge`

### tanchunsiong/videosdk-linux-qt-quickstart — descartar

- Código: 23 arquivos, 35 KB; linguagens: cpp 7 arq., h 5 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (direitos reservados implícitos; SDK Zoom proprietária))
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente Qt da SDK de vídeo Zoom com campos de sessão, assinatura e senha para entrar em sessão — `src/QtMainWindow.cpp` · `onJoinSessionClicked`
✓ Enumera câmeras, microfones e alto-falantes via helpers da SDK e popula combos da UI — `src/QtMainWindow.cpp` · `populateDeviceDropdowns`
✓ Muta e desmuta áudio do usuário local via audioHelper da SDK — `src/QtMainWindow.cpp` · `onMuteAudioClicked`
✓ Recebe frames YUV I420 de preview local e repassa ao renderizador — `src/QtPreviewVideoHandler.cpp` · `onRawDataFrameReceived`
✓ Assina e dessasina pipe de vídeo bruto de usuário remoto com resolução configurável — `src/QtRemoteVideoHandler.cpp` · `SubscribeToUser`
✓ Conversão YUV420 para RGB em software com coeficientes ITU-R BT.601 por pixel — `src/QtVideoRenderer.cpp` · `convertYUVtoRGB`
✓ Handlers implementam delegate de raw data da SDK Zoom como classe privada — `src/QtRemoteVideoHandler.h` · `IZoomVideoSDKRawDataPipeDelegate`
✗ Script de shell para executar a demo simples de entrada em sessão — `run_simple_join.sh` · `joinVideoSDKSession`

### tanchunsiong/videosdk-windows-dotnet-desktop-framework-quickstart — descartar

- Código: 39 arquivos, 131 KB; linguagens: cs 8 arq., h 6 arq., cpp 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente Win32 que entra/sai de sessão Zoom via caixa de diálogo e chama o SDK nativo — `ZoomVideoSDK.Win32/main.cpp` · `MainDialogProc`
✓ Wrapper nativo C++ do Zoom Video SDK com gerenciamento de sessão, áudio e vídeo — `ZoomVideoSDK.Win32/ZoomSDKManager.h` · `ZoomSDKManager`
✓ Delegado que implementa todos os callbacks do IZoomVideoSDK (usuários, chat, gravação etc.) — `ZoomVideoSDK.Win32/ZoomSDKManager.cpp` · `CustomZoomDelegate`
✓ Interoperabilidade C# que envolve o wrapper C++/CLI e repassa eventos de sessão — `ZoomVideoSDK.WPF/ZoomSDKInterop.cs` · `ZoomSDKInterop`
✓ Interface WPF que carrega config.json, lista dispositivos e exibe vídeo com throttle de ~30fps — `ZoomVideoSDK.WPF/MainWindow.xaml.cs` · `MainWindow`
✓ Múltiplos callbacks de compartilhamento de tela do SDK ficam vazios, sem implementação real — `ZoomVideoSDK.Win32/ZoomSDKManager.cpp` · `onUserShareStatusChanged`
✗ Pastas do SDK (sdk/x64/bin, lib, h) estão vazias com apenas .gitkeep — `sdk/x64/bin/.gitkeep`

### tanchunsiong/zoom-webhook-signature-oauth-and-rest-api-development-sample-in-nodejs — descartar

- Código: 9 arquivos, 43 KB; linguagens: js 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Rota /webhook valida o endpoint do Zoom respondendo HMAC-SHA256 do plainToken com o secret do ambiente e grava eventos em webhook.txt — `server.js` · `endpoint.url_validation`
✓ Rota /s2soauth obtém token Server-to-Server OAuth do Zoom com Basic auth (clientId:clientSecret em base64) — `server.js` · `app.get`
✓ Serviço que valida campos de tokens JWT do Meeting/Video SDK (iat, exp, role) e devolve resultados com status valid/warning/error — `services/tokenVerificationService.js` · `verifyMeetingSDKWebToken`
✓ Gera assinatura de reunião como JWT HS256 com payload {sdkKey, mn, role, iat, exp} — `server.js` · `jwt.sign`
✓ Gera assinatura do Video SDK com jsrsasign (KJUR.jws.JWS.sign HS256) — `services/videoService.js` · `generateVideoSignature`
✓ Cliente OAuth que troca authorization code e refresh token por tokens do Zoom e cacheia em arquivo de texto plano (oauthtoken.txt) — `server.js` · `fetchBearerToken`
✓ Exemplo de chamada REST autenticada com Bearer token à API do Zoom (/users/me) — `services/utils.js` · `makeApiRequestWithToken`

### tanchunsiong/zoom-webhook-signature-oauth-and-rest-api-development-sample-in-php — descartar

- Código: 14 arquivos, 25 KB; linguagens: php 10 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Valida o desafio do webhook do Zoom respondendo HMAC-SHA256 do plainToken para endpoint.url_validation — `webhook.php` · `endpoint.url_validation`
✓ Troca código de autorização OAuth por access token via POST form-urlencoded com Basic auth — `redirecturlforoauth.php` · `grant_type`
✓ Renova token usando grant_type=refresh_token recebido por query string $_GET['code'] — `oauthrefreshtoken.php` · `refresh_token`
✓ Chama a REST API do Zoom para criar reunião com Bearer token vindo de $_GET — `callapi.php` · `api.zoom.us/v2/users/me/meetings`
✓ Obtém token Server-to-Server OAuth com account_credentials e credenciais em Basic auth — `s2soauth.php` · `account_credentials`
✓ Persiste o payload do webhook gravando JSON em arquivo fixo do servidor — `webhook.php` · `file_put_contents`
✗ Gera JWT HS256 manualmente para Meeting SDK com payload sdkKey/mn/role — `meetingSDKToken2.php` · `JWT::encode`

### tanchunsiong/zoom-webhook-signature-oauth-and-rest-api-development-sample-in-python — descartar

- Código: 11 arquivos, 12 KB; linguagens: py 6 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Validação de endpoint de webhook do Zoom respondendo plainToken com HMAC-SHA256 usando o secret do OAuth — `webhook.py` · `handle_request`
✓ Troca de código de autorização por token via POST para https://zoom.us/oauth/token com Basic Auth em base64 — `redirectforoauth.py` · `handle_redirect_url_data_request`
✓ Renovação de token com grant_type=refresh_token e credenciais codificadas em Basic Auth — `oauthrefreshtoken.py` · `handle_oauth_refresh_token_data_request`
✓ Token de Server-to-Server OAuth obtido por account_credentials a partir de variáveis de ambiente via dotenv — `s2soauth.py` · `get_access_token`
✓ Geração de assinatura do Meeting SDK como JWT HS256 com exp de 48 horas — `meetingsdk.py` · `generate_signature`
✓ Rotas Flask que apenas empacotam os handlers acima e rodam em debug=True — `app.py` · `handle_post_webhook`
✓ Corpo do webhook salvo em arquivo de texto plano webhook.txt e servido por GET, sem processamento de eventos — `webhook.py` · `handle_request`
✗ Arquivo de deploy gunicorn.service presente, indicando uso como serviço simples, sem testes nem estrutura de projeto — `gunicorn.service` · `gunicorn.service`

### tarekst/jar-explorer — descartar

- Código: 18 arquivos, 24 KB; linguagens: sh 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script principal inspeciona classes de JAR com javap e decompila com CFR ou Vineflower, com cache por hash md5 — `scripts/explore-jar.sh` · `decompile_class`
✓ Resolve caminho de JAR a partir de coordenada Maven ou busca em ~/.m2 e ~/.gradle com índice em cache de 1 hora — `scripts/find-jar.sh` · `SEARCH_DIRS`
✓ Lista classes de um JAR via 'jar tf', excluindo module-info e classes internas, uma FQCN por linha — `scripts/list-jar.sh` · `resolve_jdk_tool`
✓ Busca one-shot que localiza o JAR que contém uma classe, inclusive via dependências transitivas do POM — `scripts/quick-explore.sh` · `find_jar_for_class`
✓ Resolve ferramentas do JDK (jar, javap) a partir de java.home quando não estão no PATH (Windows/Git Bash) — `scripts/resolve-java.sh` · `resolve_jdk_tool`
✓ Configura decompilador (native\|vineflower) gravando arquivo de configuração do plugin — `scripts/set-provider.sh` · `PROVIDER`
✓ Baixa o CFR 0.152 do GitHub Releases e verifica com java -jar --version — `scripts/setup-cfr.sh` · `CFR_URL`

### tavily-ai/tavily-mcp — descartar

- Código: 17 arquivos, 53 KB; linguagens: ts 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além da ideia de mascarar segredos em logs de erro (o zylos já tem egress/mascaramento no F14.3 e F26.3). As ferramentas de busca web dependem de API paga proprietária e o zylos já planeja integrações equivalentes via F28B (HTTP/OpenAPI/Composio) e cliente MCP completo (37.16), podendo consumir este servidor como plugin MCP externo sem assimilar código.
- Já no plano: F28B (28.7-28.9), 27A/37.16 (MCP cliente/servidor), F14.3/F26.3 (mascaramento e egress)

✓ Servidor MCP em TypeScript com transporte stdio e ferramentas de busca/extração web via API remota — `src/index.ts` · `TavilyClient`
✓ Ferramenta tavily_search com esquema de entrada (query, search_depth, filtros de domínio) definido inline — `src/index.ts` · `setupToolHandlers`
✓ Ferramenta tavily_extract que busca conteúdo bruto de URLs via API do Tavily — `src/index.ts` · `TavilyExtractResponse`
✓ Formatação dos resultados da API em texto legível para o modelo — `src/format-results.ts` · `formatResults`
✓ Mascaramento de chaves de API e Bearer em mensagens de erro antes de ir para stderr/logs — `src/safe-error.ts` · `maskKeys`
✓ Instruções de uso enviadas ao cliente MCP no initialize para contextualizar o modelo — `src/index.ts` · `SERVER_INSTRUCTIONS`
✓ Modo keyless sem API key que degrada ferramentas com mensagem em vez de falhar — `src/index.ts` · `IS_KEYLESS`
✓ Tratamento de SIGINT fechando o servidor MCP graciosamente — `src/index.ts` · `setupErrorHandling`

### tde6541/blue-collar-governance-plugin — descartar

- Código: 275 arquivos, 60 KB; linguagens: js 59 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F14 (14.1-14.8 livro de evidências e governança no laço), 37.3 (ganchos do laço do agente), 32.1 (marcador de conteúdo não confiável), 34.1 (classificador de risco) já cobrem com mais profundidade o que este kit esboça em JS

✓ Implementa um sistema 'buddy' que registra callouts (DRIFT, VIOLATION, PHANTOM, PRESENCE_TIMEOUT) com urgência HALT/WARN/INFORM e detecta timeout de presença do operador (dead man's switch) gravando entradas numa chain forense — `src/BuddySystem.js` · `BuddySystem`
✓ Skill de renderização que valida callouts e produz um snapshot determinístico para a rota /buddy-status — `src/BuddyStatusSkill.js` · `BuddyStatusSkill`
✓ Motor de 'change orders' que normaliza pedidos gerados só de callouts DRIFT, decide APPROVED/REJECTED/DEFERRED e mapeia DEFERRED para entrada de continuidade — `src/ChangeOrderEngine.js` · `ChangeOrderEngine`
✓ Renderiza visão de 'forensic chain' com tipos de entrada CLAIM/EVIDENCE/GAP/FINDING/OPERATOR_ACTION e resumo por tipo — `src/CompressedHistoryTrustSkills.js` · `CompressedHistoryTrustSkills`
✓ Agrega sinais de múltiplas superfícies (walk, board, continuidade, risco, forense) para um 'prevention record', falhando com HOLD_INSUFFICIENT_EVIDENCE se não houver sinal capturado — `src/CompressedGovernanceHealthSkills.js` · `CompressedGovernanceHealthSkills`
✓ Skill de censo que valida identidade do repositório, postura git local e inventário enviado, calculando superfícies ausentes — `src/CensusSkill.js` · `CensusSkill`
✓ Coleção de ~60 módulos JS/especs/golden tests que são essencialmente validação de esquema + renderização de relatórios markdown, sem integração com runtime de agente real — `src/SkinFramework.js` · `SkinFramework`
✓ Hooks do Claude Code apenas declaram comandos de governança; o trecho do repositório não mostra mecanismo executável de laço do agente além do JSON de hooks — `hooks/hooks.json` · `run-governance-hook`

### teese999/dopamine — descartar

- Código: 10 arquivos, 21 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook de Claude Code com dois modos: 'degrade' (abre YouTube Shorts ou Instagram Reels) e 'progress' (abre artigo sobre o tópico atual) — `entertainment.py` · `extract_topic`
✓ Extrai palavras-chave técnicas da entrada de ferramentas (extensões de arquivo e regex de tecnologias como rust, cargo, docker) — `entertainment.py` · `NOISE_WORDS`
✓ Estado de sessão persistido em arquivos JSON no diretório temporário, com limpeza de sessões antigas (3 h) — `entertainment.py` · `cleanup_stale_sessions`
✓ Detecta o navegador padrão no macOS lendo as preferências do LaunchServices — `entertainment.py` · `detect_browser_mac`
✓ Posiciona a janela do navegador ao lado da janela do terminal usando AppleScript via osascript — `entertainment.py` · `position_window_mac`
✓ Abre URL em janela nova dimensionada (400x750 para Shorts/Reels, 800x900 para artigos) por navegador (Chrome, Safari, Firefox, Arc) — `entertainment.py` · `open_new_window`
✗ Distribuído como plugin do Claude Code (manifesto de marketplace e comando slash), não como biblioteca ou ferramenta reutilizável — `.claude-plugin/plugin.json` · `plugin.json`

### tenfoldmarc/website-builder-setup — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório contém apenas dois arquivos de documentação, nenhum com código — `README.md` · `website-builder-setup`
✓ O único conteúdo além do README é um arquivo de skill em Markdown, sem qualquer fonte — `website-builder-setup/SKILL.md` · `website-builder-setup`
✓ A árvore declara nenhuma linguagem com bytes de código e tamanho total de 0 KB — `README.md` · `website-builder-setup`

### thecolliny/thank-you-claude — descartar

- Código: 28 arquivos, 48 KB; linguagens: py 3 arq.; licença detectada: LICENSE: Creative Commons Legal Code  (modelo: Creative Commons (legal code, sem variante identificada))
- Serve ao zylos: nada
- Já no plano: não

✓ CLI que monta mensagens de agradecimento escolhendo aleatoriamente seções de um pool JSON e grava estado em ~/.claude/thank-you-claude — `tyc_core.py` · `assemble_message`
✓ Calcula quantas mensagens enviar conforme a cota restante e o plano (pro, max_5x, max_20x) — `tyc_core.py` · `calculate_message_count`
✓ Instala/desinstala um wrapper de statusline no settings.json do Claude Code preservando o comando original — `tyc_core.py` · `install_statusline`
✓ Wrapper de statusline que captura rate_limits do stdin JSON e grava em state.json com escrita atômica antes de encaminhar ao statusline original — `bin/tyc_statusline.py` · `main`
✓ Abre claude.ai/settings/usage com Playwright usando o perfil do navegador do usuário e intercepta respostas da API de usage — `tyc_scheduler.py` · `read_usage_page`
✓ Cria tarefa agendada semanal no Windows via schtasks 10 minutos antes do reset da cota — `tyc_scheduler.py` · `_create_windows_task`
✓ Verifica condições de envio (cota >5%, dentro de 30 min do reset, extra usage desligado, não enviado no ciclo) — `tyc_scheduler.py` · `check_send_conditions`
✓ Detecta o plano do usuário (pro/max_5x/max_20x) a partir da página de usage ou dados da API — `tyc_scheduler.py` · `_detect_plan`

### thedavidwhiteside/claude-code-tokenbudget — descartar

- Código: 21 arquivos, 14 KB; linguagens: py 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 16.7 (cotas por tenant), 35.2 (gasto aprovado e contabilizado em código), 25.2 (eficiência de tokens)

✓ Hook UserPromptSubmit que bloqueia o prompt quando cota diária, semanal (janela rolante de 7 dias) ou mensal de tokens é excedida, com avisos em 85% e 95% — `hooks/enforce_quota.py` · `main`
✓ Camada compartilhada de dados que lê/escreve ledgers JSON por dia em ~/.claude-token-quota, com limpeza de arquivos antigos — `hooks/quota_store.py` · `QuotaStore`
✓ Stop hook que lê o usage da última mensagem do transcript JSONL (incluindo cache_read/cache_write) e soma ao ledger do dia — `hooks/track_tokens.py` · `get_last_usage`
✓ Mecanismo de snooze que adiciona tokens extras a todas as cotas até meia-noite via arquivo snooze.json — `hooks/quota_store.py` · `get_snooze`
✓ CLI manual que renderiza barras de uso diário/semanal/mensal com estimativa de custo por TOKEN_QUOTA_COST_PER_M — `hooks/quota_status.py` · `_render_bar`
✓ Testes do plugin em Python — `tests/test_plugin.py` · `test_plugin`
✗ Plugin empacotado para o marketplace do Claude Code com manifestos e skills de documentação — `.claude-plugin/plugin.json` · `plugin`

### thedavidwhiteside/claude-code-tokenmiser — descartar

- Código: 21 arquivos, 14 KB; linguagens: py 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 16.7 (cotas por tenant no gateway), 35.2 (gasto aprovado e contabilizado em código) e 25.2 (eficiência de tokens) já cobrem rastreamento e bloqueio de uso/custo; hooks 37.3 cobrem ganchos de laço no próprio agente

✓ Gancho UserPromptSubmit que bloqueia o prompt quando a cota diária/semanal/mensal de tokens é excedida, devolvendo {"decision":"block"} — `hooks/enforce_quota.py` · `main`
✓ Camada de acesso a dados compartilhada: ledger JSON por dia em ~/.claude-token-quota, com totais do período, limpeza de ledgers antigos e estado de snooze — `hooks/quota_store.py` · `QuotaStore`
✓ Gancho Stop que lê o usage da última mensagem assistente do transcript JSONL (input, output, cache_read, cache_write) e acumula no ledger do dia — `hooks/track_tokens.py` · `get_last_usage`
✓ Snooze adiciona tokens extras a todos os limites até a meia-noite via arquivo snooze.json — `hooks/snooze.py` · `write_snooze`
✓ Ferramenta de status em terminal que renderiza barra de uso, custo estimado em dólar (TOKEN_QUOTA_COST_PER_M) e avisos de retenção insuficiente — `hooks/quota_status.py` · `_render_bar`
✓ Teste de plugin no CI do GitHub — `tests/test_plugin.py` · `test_plugin.py`
✗ Empacotado como plugin de marketplace do Claude Code com skills (snooze, status) apenas como documentação markdown — `.claude-plugin/plugin.json` · `plugin.json`

### thedoublejay/please-optimize-my-claude — descartar

- Código: 22 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore não contém nenhum arquivo de código (.rs, .py, .js etc.), apenas Markdown, YAML de CI e templates — `README.md` · `please-optimize-my-claude`
✗ Pasta de skills só com documentação em Markdown (SKILL.md e referência de boas práticas), sem implementação — `skills/please-optimize-my-claude/SKILL.md` · `SKILL.md`
✗ Comando do plugin definido só como Markdown, sem lógica executável — `commands/pomc.md` · `pomc`
✗ Exemplo de saída é um relatório em Markdown, não um artefato de código — `examples/sample-report.md` · `sample-report.md`
✗ Plugin empacotado apenas como manifesto JSON do Claude Code, sem binário ou biblioteca — `.claude-plugin/plugin.json` · `plugin.json`
✗ CI é só lint de Markdown (markdownlint), não testa nenhum código — `.github/workflows/ci.yml` · `ci.yml`
✗ Conteúdo de referência é texto de best practices sincronizado por workflow, sem código — `skills/please-optimize-my-claude/references/best-practices.md` · `best-practices.md`
✗ Licença MIT declarada no repositório — `LICENSE` · `LICENSE`

### threemachines/i-ching — descartar

- Código: 24 arquivos, 54 KB; linguagens: rs 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É uma biblioteca de divinação com servidor MCP de exemplo; o núcleo MCP do zylos (F27.1) já é muito mais completo, e nada do domínio ou dos mecanismos (embed JSON, CLI clap, stdio) traz algo que o plano não cubra com melhor qualidade.
- Já no plano: F27 (27.1 núcleo MCP, 27.2 transporte stdio); F13.4 examples; não há nada fora dessas coberturas

✓ Implementa o método das três moedas (somatório 2/3 por moeda, linhas 6-9) para lançar uma leitura de 6 linhas — `src/core/divination.rs` · `cast_reading`
✓ Servidor MCP via stdio com jsonrpc_stdio_server expondo as ferramentas cast_hexagram e interpret_reading — `src/bin/mcp_server.rs` · `handle_cast_hexagram`
✓ Carrega dados dos 64 hexagramas embutidos no binário com include_str!, com fallback para arquivos externos — `src/core/data.rs` · `load_embedded`
✓ Calcula o número do hexagrama primário por polência das linhas e gera o hexagrama transformado a partir das linhas mutáveis — `src/core/reading.rs` · `transformed_hexagram`
✓ CLI com clap que aceita entrada como número 1-64, caractere Unicode ䷀-䷿, formato 32→34 ou seis números tradicionais 6,7,8,9 — `src/cli.rs` · `try_parse_changing_hexagram`
✓ Converte números tradicionais 6/7/8/9 em linhas Yin/Yang velhas/novas com validação de erro — `src/core/reading.rs` · `from_traditional_number`
✓ Cria leitura a partir de números de linha específicos com validação (valores fora de 6-9 retornam erro) — `src/core/divination.rs` · `cast_reading_from_numbers`

### tj/commander.js — descartar

- Código: 220 arquivos, 127 KB; linguagens: js 9 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Exporta classes Command, Option, Argument e Help e um programa singleton — `index.js` · `Command`
✓ Argumentos posicionais com sintaxe <required> [optional] e sufixo variadic... — `lib/argument.js` · `Argument`
✓ Opções com negação --no-, presets, variáveis de ambiente e valores implícitos — `lib/option.js` · `DualOptions`
✓ Sugestão de comandos/opções parecidos por distância de Damerau-Levenshtein — `lib/suggestSimilar.js` · `suggestSimilar`
✓ Subcomandos executáveis que delegam a arquivos externos via child_process — `lib/command.js` · `_executableHandler`
✓ Ajuda formatável com largura, cores, agrupamento e ordenação — `lib/help.js` · `visibleOptions`
✓ Erros com código e exitCode sugerido — `lib/error.js` · `CommanderError`

### tmux/tmux — descartar

- Código: 907 arquivos, 98 KB; linguagens: sh 411 arq., c 210 arq., h 10 arq., py 3 arq.; licença detectada: COPYING: Copyright (c) Various Authors  (modelo: ISC/BSD-style (permissiva; COPYRIGHT 'Copyright (c) Various Authors', cabeçalhos ISC nos arquivos))
- Serve ao zylos: Nada diretamente: o zylos já tem daemon, supervisor e CLI próprios em Rust. Apenas padrões genéricos (tabela declarativa de comandos, fuzzing do parser, tratamento de SIGCHLD/filhos) servem de inspiração — já cobertos ou equivalentes no plano (F20, F26.2, 37.11).
- Já no plano: não

✓ Tabela de comandos com entradas declarativas (struct cmd_entry) registradas estaticamente, padrão de dispatch de comandos — `cmd.c` · `cmd_table`
✓ Servidor daemonizado que aceita clientes por socket Unix com controle de permissão do socket (chmod conforme anexado) — `server.c` · `server_create_socket`
✓ Lidança de SIGCHLD com waitpid WNOHANG rastreando exit status dos filhos por pid — `server.c` · `server_child_exited`
✓ Sistema de alertas de janela (bell/activity/silence) com fila, timer por opção e ações configuráveis — `alerts.c` · `alerts_queue`
✓ Parser de argumentos com template de flags, argumento opcional, limites inferior/superior e callbacks de tipo — `arguments.c` · `args_parse`
✓ Fila de comandos para execução atrasada/inserida com continuação entre clientes (cmdq) — `cfg.c` · `cmdq_append`
✓ Fuzzing dedicado de parser, formato, entrada de terminal, JSON e layout — `fuzz/input-fuzzer.c` · `LLVMFuzzerTestOneInput`
✗ Fuzzing dedicado de parser, formato, entrada de terminal, JSON, layout e imsg — `fuzz/cmd-parse-fuzzer.c` · `cmd-parse-fuzzer`

### todd-chamberlain/claude-channel-mattermost — descartar

- Código: 12 arquivos, 37 KB; linguagens: ts 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco: as ideias de pairing por código com expiração e de aprovação por veredito no chat já existem no plano (15.8, 35.3, 37.19). A pasta inbox e o assertSendable contra envio do próprio estado são detalhes triviais.
- Já no plano: 15.8, 35.3, 37.19 (canais e aprovação fora do cockpit)

✓ Servidor MCP autocontido com transporte stdio que conecta ao Mattermost via WebSocket e REST — `server.ts` · `StdioServerTransport`
✓ Controle de acesso com políticas de DM (pairing, allowlist, disabled) e grupos com exigência de menção — `server.ts` · `GroupPolicy`
✓ Emparelhamento com códigos pendentes que expiram por tempo — `server.ts` · `pruneExpired`
✓ Portão de saída que só permite enviar a chats na allowlist, resolvendo canal DM para usuário — `server.ts` · `assertAllowedChat`
✓ Gravação atômica do estado de acesso com chmod 0600 e renomeação de arquivo corrompido — `server.ts` · `saveAccess`
✓ Envio de arquivos para o Mattermost respeitando tamanho máximo — `server.ts` · `mmUploadFile`
✓ Aprovação de pedidos por veredito em mensagem (y/n com id de requisição) — `server.ts` · `VERDICT_RAW_RE`

### tomasvenkrbec/lazyline — descartar

- Código: 52 arquivos, 106 KB; linguagens: py 13 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI que executa um comando sob line_profiler com opções de exibição, filtro e exportação — `src/lazyline/__main__.py` · `_parse_run_args`
✓ Descoberta de módulos Python (pacotes regulares e namespace) para registrar no profiler — `src/lazyline/discovery.py` · `discover_modules`
✓ Instrumentação de workers de multiprocessing via monkey-patch de _process_worker e pool.worker — `src/lazyline/parallel.py` · `profiling_hooks`
✓ Rastreamento de memória por linha com tracemalloc (deltas entre snapshots) — `src/lazyline/memory.py` · `start_tracking`
✓ Serialização de resultados em JSON com esquema versionado (versão 1) e sanitização de ANSI — `src/lazyline/export.py` · `from_dict`
✓ Modelos de dados do perfil (linha, função, execução) como dataclasses — `src/lazyline/models.py` · `ProfileRun`
✓ Execução do comando alvo via runpy/entry_point com profiler habilitado por contagem — `src/lazyline/profiling.py` · `execute_command`
✓ Relatório de terminal com pygments, unidades automáticas de tempo e colunas calculadas — `src/lazyline/reporting.py` · `_auto_select_unit`

### tomjwxf/protect-mcp-plugin — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Skill chamada enforce (aparentemente prompts de instrução, não implementação) — `skills/enforce/SKILL.md` · `enforce`
✓ Skill de red-team em formato de documento, sem lógica executável — `skills/red-team/SKILL.md` · `red-team`
✓ Skill shadow em Markdown, sem função ou struct — `skills/shadow/SKILL.md` · `shadow`
✓ Skill verify em Markdown; nada para integrar via código — `skills/verify/SKILL.md` · `verify`
✗ Árvore tem 9 arquivos e nenhuma linguagem de código (0 bytes de código), nenhum arquivo fonte .rs/.py/.ts — `.claude-plugin/plugin.json` · `plugin.json`
✗ Repositório é um plugin para Claude com skills em Markdown puro, não código — `skills/enforce/SKILL.md` · `SKILL.md`
✗ Licença MIT definida, mas licença não salva a ausência de código — `LICENSE` · `LICENSE`

### ton-org/blueprint — descartar

- Código: 105 arquivos, 11 KB; linguagens: ts 60 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com registro de comandos (create, run, build, set, test, verify, convert, rename, pack, snapshot) e suporte a plugins que adicionam runners — `src/cli/cli.ts` · `runners`
✓ Compila contratos FunC e gera artefatos com hash da célula e código Fift gravados em disco — `src/build.ts` · `buildOne`
✓ Executa scripts do usuário com um provedor de rede criado por argumentos de CLI — `src/cli/run.ts` · `createNetworkProvider`
✓ Abstração de provedores de envio com implementações Deeplink, Mnemonic e TonConnect — `src/network/send/TonConnectProvider.ts` · `TonConnectProvider`
✓ Sistema de templates com substituição de placeholders para scaffolding de projetos — `src/template.ts` · `executeTemplate`
✓ Cliente de verificação de código-fonte de contratos na rede, com fluxo e pagamento — `src/verify/VerifierClient.ts` · `VerifierClient`
✓ Interface de UI abstrata usada pelos comandos (implementada com Inquirer) — `src/ui/UIProvider.ts` · `UIProvider`

### test-mesh/testmesh — indisponível

repositório inexistente ou privado
