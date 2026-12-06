# Catálogo — lote 064

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 1 · descartar 49 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [justi/claude-code-project-boundary](https://github.com/justi/claude-code-project-boundary) | garimpar | Hooks de segurança em bash com detección de comandos destrutivos e limites de projeto bem testados, mecanismo concreto mas em shell script, não Rust, exigindo portagem para o plano. |
| 2 | [jucor/clojure-lsp-plugin](https://github.com/jucor/clojure-lsp-plugin) | descartar | Repositório sem nenhum arquivo de código (apenas plugin.json, .lsp.json, README e LICENSE), nada executável para avaliar ou reaproveitar. |
| 3 | [juergenbr/claude-plugin-sailfishos-dev](https://github.com/juergenbr/claude-plugin-sailfishos-dev) | descartar | Plugin de skills em Markdown para desenvolvimento SailfishOS, com scripts shell de sondagem de host; nada reutilizável para o núcleo Rust do zylos. |
| 4 | [juliangruber/balanced-match](https://github.com/juliangruber/balanced-match) | descartar | Micro utilitário JS (~1,5 KB) para achar delimitadores balanceados em string, sem relação com agentes/gateway do zylos e sem mecanismo reaproveitável que o plano não cubra. |
| 5 | [jumjumiasbullah-08/kms-v01](https://github.com/jumjumiasbullah-08/kms-v01) | descartar | Sistema PHP de gestão documental (KMS) para instituição pública, sem relação com agentes de IA, CLI Rust nem nenhum mecanismo do zylos. |
| 6 | [just-zoomit/zoom-websockets](https://github.com/just-zoomit/zoom-websockets) | descartar | Hello world de OAuth do Zoom em um único arquivo Node/Express (~1,6 KB), sem relação com agentes de IA, Rust ou qualquer mecanismo reaproveitável pelo zylos. |
| 7 | [justice8096/dyscalculia-support-skill](https://github.com/justice8096/dyscalculia-support-skill) | descartar | Skill de acessibilidade para discalculia com um pequeno linter estático em TypeScript; domínio e formato (plugin Claude/markdown) não servem ao zylos e o código é trivial. |
| 8 | [justice8096/dyslexia-support-skill](https://github.com/justice8096/dyslexia-support-skill) | descartar | Skill de acessibilidade para dislexia em TypeScript/markdown, sem relação com o núcleo Rust do zylos; é conteúdo de domínio (educacional) empacotado como plugin Claude, não mecanismo reaproveitável. |
| 9 | [juuni26/claude-notif-sound](https://github.com/juuni26/claude-notif-sound) | descartar | Plugin de som/notificação para Claude Code em shell/Python, sem mecanismo reaproveitável para um agente de IA em Rust; o plano já cobre hooks e eventos equivalentes. |
| 10 | [jyl123/resume-to-website](https://github.com/jyl123/resume-to-website) | descartar | Não há código nenhum: 0 bytes de código, só arquivos de skill Markdown e metadados de plugin Claude. |
| 11 | [karpathy/minbpe](https://github.com/karpathy/minbpe) | descartar | Tokenizador BPE didático em Python, sem relação com agentes de IA ou com a pilha Rust do zylos; categoria FERRAMENTAS_CLI antiga não se sustenta pelo código. |
| 12 | [karpathy/nanogpt](https://github.com/karpathy/nanogpt) | descartar | Código real e bem escrito, mas é Python/PyTorch de treino de GPT-2, sem qualquer relação com agentes de IA, gateway, CLI, MCP ou qualquer componente do zylos. |
| 13 | [kassane/espressif-toolchains-research](https://github.com/kassane/espressif-toolchains-research) | descartar | Pesquisa de paridade de toolchains embarcados (Xtensa/ESP32) em C/Zig/Rust/D — nenhum mecanismo aplicável a agentes de IA. |
| 14 | [kayossouza/claude-workshop](https://github.com/kayossouza/claude-workshop) | descartar | Scripts shell/AppleScript de conveniência no macOS (organizar janelas, música, voice trigger) sem relação com agentes de IA em Rust; nada reaproveitável para o zylos. |
| 15 | [keplerbrowser/plugin](https://github.com/keplerbrowser/plugin) | descartar | Repositório sem nenhum código real: só arquivos de configuração/manifesto (JSON), documentação e skills em Markdown, com zero bytes de código. |
| 16 | [kernelmethod/scrapling](https://github.com/kernelmethod/scrapling) | descartar | Crawler web em Go, ~5 KB, três arquivos triviais; nada que o plano do zylos já não cubra com mais profundidade (zylos-rastreador, item 34.6). |
| 17 | [kidkujoe/visual-test-pro](https://github.com/kidkujoe/visual-test-pro) | descartar | Pacote de arquivos .md de comandos de prompt para Claude Code (com scripts shell de instalação/build), sem código de aplicação real — não é código Rust nem mecanismo reutilizável ao zylos. |
| 18 | [kikuchiyo1221/claude-shopee-review-plugin](https://github.com/kikuchiyo1221/claude-shopee-review-plugin) | descartar | Não há código algum: só plugin.json, README, LICENSE, .gitignore e um SKILL.md de skill de prompt (avaliação de produtos Shopee), sem relação com Rust, agentes, gateway ou qualquer fase do plano. |
| 19 | [kingpeque/coinvoyage-paykit](https://github.com/kingpeque/coinvoyage-paykit) | descartar | Servidor MCP TypeScript fino e específico do serviço pago CoinVoyage (pagamentos cripto): só empacota chamadas HTTP REST de um SaaS em ferramentas MCP; não é Rust, não tem mecanismo reaproveitável e pagamentos cripto não fazem parte do escopo do zylos. |
| 20 | [kmmz/analyst_never_sleep](https://github.com/kmmz/analyst_never_sleep) | descartar | Não há nenhum código real: 10 arquivos, zero bytes de código, apenas README, SKILL.md em Markdown e dois JSON de empacotamento para plugin do Claude — é um pacote de prompts/documentos, não software. |
| 21 | [koalaman/shellcheck-precommit](https://github.com/koalaman/shellcheck-precommit) | descartar | Repositório sem nenhum código: só manifestos YAML do pre-commit, template de README e um script de atualização; não há mecanismo reaproveitável para o zylos. |
| 22 | [kpdecker/jsdiff](https://github.com/kpdecker/jsdiff) | descartar | Biblioteca TypeScript madura de diff/patch (Myers) sem mecanismo novo que o plano não cubra; o zylos é Rust e diffs já são implícitos no trabalho com PRs e patches. |
| 23 | [kunsanglee/sync-my-skills](https://github.com/kunsanglee/sync-my-skills) | descartar | Não há código real: apenas arquivos de manifesto e README, sem nenhum byte de código executável. |
| 24 | [kuvopllc/yrdsl](https://github.com/kuvopllc/yrdsl) | descartar | Código real, mas é um produto SaaS de vendas de garagem (landing, viewer React, MCP de CRUD de itens) em TypeScript, sem nada reaproveitável para agentes de IA em Rust; categoria CLI também não bate. |
| 25 | [kvreem/claude-cast](https://github.com/kvreem/claude-cast) | descartar | Plugin/MCP de streaming de Twitch/YouTube/Kick com TUI em tmux — código TypeScript real, porém totalmente fora do escopo do zylos (agentes de IA, gateway, cockpit, sandbox) |
| 26 | [lambdao-dev/claude-project-setup-plugin](https://github.com/lambdao-dev/claude-project-setup-plugin) | descartar | Não há código real: 18 arquivos somam ~0 KB, com um único script sh de 482 bytes e todo o resto é Markdown/json de plugin Claude Code; nada reaproveitável em Rust. |
| 27 | [legalzoom/claude-plugins](https://github.com/legalzoom/claude-plugins) | descartar | Não há código real: só Markdown, JSON de manifesto e config MCP, sem bytes de código em nenhuma linguagem; é conteúdo de plugin do Claude Code, não mecanismo reaproveitável em Rust. |
| 28 | [lemonbuzzer123/tenderb_claude_plugin](https://github.com/lemonbuzzer123/tenderb_claude_plugin) | descartar | Não há código real: 29 arquivos são só Markdown (comandos e skills) para plugin do Claude Code voltado a licitações, sem nenhum byte de código. |
| 29 | [lichess-org/compression](https://github.com/lichess-org/compression) | descartar | Biblioteca Scala para comprimir histórico de partidas de xadrez (PGN/clocks) com bitboards e Huffman; sem qualquer relação com agentes de IA, gateway, CLI ou infra do zylos, além de licença AGPL incompatível. |
| 30 | [light-space/light-mcp](https://github.com/light-space/light-mcp) | descartar | Não há nenhum código real: só manifestos de plugin Claude e README, sem licença e sem arquivo de código. |
| 31 | [lorhard/lorkinsey](https://github.com/lorhard/lorkinsey) | descartar | Não há nenhum código real: só JSONs de metadados de plugins e arquivos SKILL.md de prompts, sem linguagem de programação detectada. |
| 32 | [luals/lua-language-server](https://github.com/luals/lua-language-server) | descartar | Language Server completo para Lua em Lua/C++ maduro, mas fora do escopo do zylos: linguagem-alvo errada e mecanismo já coberto pelo item 37.18 (LSP) |
| 33 | [macworld/claude-live-title](https://github.com/macworld/claude-live-title) | descartar | Plugin de shell para renomear abas de sessão do Claude Code; nada de agentes Rust, gateway, sandbox ou coordenação que o zylos não já cobre. |
| 34 | [madanc/koko-credit-card-plugin](https://github.com/madanc/koko-credit-card-plugin) | descartar | Sem nenhum código real: só manifestos de plugin (.claude-plugin/plugin.json, .mcp.json), README e Markdown de skill, 0 KB de código. |
| 35 | [makenotion/claude-code-notion-plugin](https://github.com/makenotion/claude-code-notion-plugin) | descartar | Sem código real: é um pacote de prompts/skills em Markdown para Claude Code integrado ao Notion, sem linguagem de programação nem mecanismo executável. |
| 36 | [mangollc/claude-seo-skill](https://github.com/mangollc/claude-seo-skill) | descartar | Sem nenhum código real: 25 arquivos são só Markdown de prompts/comandos SEO para o Claude (skills), sem licença e sem mecanismo executável. |
| 37 | [mangrovetechnologies/mangrove-trader-plugin](https://github.com/mangrovetechnologies/mangrove-trader-plugin) | descartar | Plugin Python específico de Claude Code para pagamentos x402 numa API comercial única (Mangrove Traders), sem mecanismo genérico reaproveitável em Rust para o zylos. |
| 38 | [manikumarkv/devrunway-claude-plugin](https://github.com/manikumarkv/devrunway-claude-plugin) | descartar | Plugin de hooks Bash e acervos de skills em Markdown para o Claude Code; o pouco de código real (scripts sh/py de lint) não traz mecanismo reaproveitável ao zylos em Rust |
| 39 | [marian-kamenistak/claude-email-assistant](https://github.com/marian-kamenistak/claude-email-assistant) | descartar | Projeto shell de ~7 KB que só orquestra o Claude Code via launchd para triagem de e-mail; sem código Rust ou mecanismo reaproveitável. |
| 40 | [mark-kimura/consensus-plugin](https://github.com/mark-kimura/consensus-plugin) | descartar | Plugin Python/bash para Claude Code que consulta provedores de IA em paralelo para 'consenso'; sem relação com Rust nem com as fases do plano, e o consenso multiprovedor já está coberto. |
| 41 | [marshallpierce/rust-base64](https://github.com/marshallpierce/rust-base64) | descartar | Biblioteca base64 madura e genérica, útil só como dependência de crates.io, sem mecanismo novo que o plano do zylos não cubra. |
| 42 | [martelgpt10/subconscious](https://github.com/martelgpt10/subconscious) | descartar | Não há código real: apenas 6 arquivos de documentação/markdown (skills em SKILL.md e um plugin.json), sem bytes de código em nenhuma linguagem, sem licença. |
| 43 | [martinemde/starship-claude](https://github.com/martinemde/starship-claude) | descartar | É um plugin de tema/statusline em Bash para o Starship com o Claude Code (shell + TOML + fixtures), sem Rust e sem mecanismo aproveitável ao zylos. |
| 44 | [mathildespring/grounded-leader-plugin](https://github.com/mathildespring/grounded-leader-plugin) | descartar | Repositório sem nenhum código real: só Markdown e JSON de manifesto de plugin Claude, sem licença; nada mecanicamente reaproveitável ao zylos. |
| 45 | [matjic/cc-terminal-notifier](https://github.com/matjic/cc-terminal-notifier) | descartar | Script TypeScript minúsculo que imprime sequências de escape OSC/bell no terminal via hooks do Claude Code; notificações de pergunta/permissão/fim já são cobertas pelo cockpit, canais e desktop no plano. |
| 46 | [matklad/once_cell](https://github.com/matklad/once_cell) | descartar | Biblioteca utilitária de células de inicialização única, madura e amplamente adotada; não é um repositório a garimpar, no máximo uma dependência trivial do Cargo. |
| 47 | [mayeedwin/angular-plugin](https://github.com/mayeedwin/angular-plugin) | descartar | Pacote de skills/comandos em Markdown para um plugin do Claude voltado a Angular, com apenas três scripts de apoio (hook de mensagem de commit e lint via shell); nada em Rust e nenhum mecanismo reaproveitável ao zylos. |
| 48 | [maziarzamani/eloverblik-mcp](https://github.com/maziarzamani/eloverblik-mcp) | descartar | MCP servidor TypeScript específico da API dinamarquesa ElOverblik (dados de eletricidade), domínio e código sem mecanismo genérico que o plano do zylos não cubra. |
| 49 | [mcgo/claude-code-security-audit](https://github.com/mcgo/claude-code-security-audit) | descartar | Não há código real: apenas um shell script de instalação de skill (symlink) e documentos/prompts em Markdown/HTML, sem mecanismo executável reaproveitável. |
| 50 | [mergifyio/mergify-cli](https://github.com/mergifyio/mergify-cli) | descartar | Não há código real do CLI: o único código no repositório é um instalador shell de binário pré-compilado; o resto são skills em Markdown e configuração, com licença proprietária (Copyright Mergify). |

## Detalhe por repositório

### justi/claude-code-project-boundary — garimpar

- Código: 56 arquivos, 86 KB; linguagens: sh 21 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A filosofia e o catálogo de bypasses (wrapper stripping, heredoc, expansão de variável, git -C, caminhos do Windows) servem de especificação e lista de casos de teste para os portões de comando do zylos (F14 egress, item 34.1 classificador de risco, F17 sandbox nativo no Windows). Implementar direto não serve — é bash, não Rust — mas a taxonomia de ataques e os true negatives são reaproveitáveis como fixtures de teste e desenho do verificador de comandos antes da execução.
- Já no plano: Parcialmente: 34.1 (classificador de risco de comando), 14.3 (egress), 17.10-17.12 (sandbox nativo por SO), 32.1 (marcador de conteúdo não confiável) cobrem o espaço; não cobrem o catálogo específico de bypasses deste repo como baseline de teste.

✓ Hook guarda pre-tool-use que lê JSON do Claude Code via jq, com canário aleatório anti-shim e falha fechada (exit 2) se jq não existir — `hooks/guard.sh` · `_pb_canary_k`
✓ Rastreia `cd` fora do projeto entre comandos encadeados e bloqueia verbos destrutivos (rm, mv, curl, git clean -f, reset --hard, push --force) nesse contexto — `hooks/lib/cd_destructive_walker.sh` · `block_destructive_in_outside_context`
✓ Bloqueia expansões de variável ($VAR, $1, $@) e substituições de comando ($(), backticks) fora de aspas simples, porque o guarda não pode inspecionar o valor final — `hooks/lib/expansion_blocks.sh` · `block_unexpanded_var`
✓ Analisador de tokens que ignora wrappers (sudo, env, nice, timeout), prefixos VAR=val, flags e caminhos de binário para achar o verbo real do comando — `hooks/lib/command_name.sh` · `_cn_find_verb_idx`
✓ Bloqueia git destrutivo com alvo fora do projeto via -C/--git-dir/--work-tree, distinguindo subcomando (evita falso positivo em mensagens de commit) — `hooks/lib/git_walkers.sh` · `block_git_C_destructive`
✓ Normaliza caminhos do Windows (C:\, UNC, C:foo) via cygpath no MSYS2 e falha fechada no Linux/macOS, incluindo tokens dentro do COMMAND — `hooks/guard.sh` · `_pb_normalize_windows_path`
✓ Sanitiza corpos de heredoc com delimitador citado para não disparar detecção de substituição em bytes literais, com fallback fail-closed em entrada ambígua — `hooks/lib/heredoc.sh` · `blank_quoted_heredoc_bodies`
✗ Suíte de reprodução de bypass com dezenas de casos (incluindo pentest e Windows smoke) validando que os desvios foram fechados — `tests/test_bypass_reproducers_pentest.sh` · `test_bypass_reproducers_pentest`

### jucor/clojure-lsp-plugin — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém somente 4 arquivos e nenhuma linguagem com bytes de código detectados — `README.md` · `nenhum símbolo — o trecho do arquivo não traz código (simbolo-nao-achado)`
✗ Manifesto de plugin do Claude (configuração declarativa, não código) — `.claude-plugin/plugin.json` · `nenhum símbolo — sem trecho de código (simbolo-nao-achado)`
✗ Arquivo de configuração LSP declarativo, sem lógica implementada — `.lsp.json` · `nenhum símbolo — sem trecho de código (simbolo-nao-achado)`
✗ Arquivo de licença Apache-2.0, sem conteúdo técnico — `LICENSE` · `nenhum símbolo — arquivo de licença (simbolo-nao-achado)`

### juergenbr/claude-plugin-sailfishos-dev — descartar

- Código: 23 arquivos, 6 KB; linguagens: sh 3 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera páginas de documentação copiando corpos dos arquivos de skill, para fonte única de verdade — `scripts/build-docs.py` · `body`
✓ Detecta o perfil de host de desenvolvimento (Linux nativo, macOS via UTM, VM interna) lendo uname e presença do sfdk — `scripts/detect-host.sh` · `MARKER`
✓ Lint que falha se o plugin contiver literais de versão, caminhos pessoais ou credenciais — `scripts/lint-generic.sh` · `check`
✓ Sonda o sistema por capacidades de build engine do SailfishOS emitindo pares chave=valor — `scripts/sfos-probe.sh` · `emit`
✗ Skills são arquivos de referência em Markdown, sem código executável — `skills/sailfishos-dev/SKILL.md` · `SKILL.md`
✗ Definição do plugin Claude apenas com metadados — `.claude-plugin/plugin.json` · `plugin.json`

### juliangruber/balanced-match — descartar

- Código: 16 arquivos, 2 KB; linguagens: ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Exporta função única que localiza um par de delimitadores (string ou RegExp) numa string e devolve início, fim, corpo e partes antes/depois — `src/index.ts` · `balanced`
✓ Resolve delimitadores dados como RegExp casando-os contra a string antes de localizar — `src/index.ts` · `maybeMatch`
✓ Implementa o algoritmo de range com pilha de posições de abertura para achar o par balanceado correto, inclusive quando a e b são iguais — `src/index.ts` · `range`
✓ A função range retorna undefined quando não há par balanceado, e um par ordenado [inicio, fim] quando há — `src/index.ts` · `range`
✓ O caso a === b é tratado cedo, devolvendo diretamente a primeira abertura e o próximo fechamento — `src/index.ts` · `balanced`

### jumjumiasbullah-08/kms-v01 — descartar

- Código: 982 arquivos, 86 KB; linguagens: php 154 arq., js 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Login por sessão PHP com redirecionamento por papel do usuário via AJAX para function/login.php — `index.php` · `loginForm`
✓ Dashboard admin consulta contagens de usuários, categorias e documentos direto no MySQL com mysqli — `admin/index.php` · `queryUsers`
✓ Painel espelhado para papel 'asn' com a mesma lógica de contagem — `asn/index.php` · `queryDokumen`
✓ Painel espelhado para papel 'staff', cópia quase idêntica do admin — `staff/index.php` · `queryCategories`
✓ Exclusão de notificações por GET com SQL interpolado por string (vulnerável a injeção) — `admin/clear_kategori.php` · `notif_kategori`
✓ Marcação de leitura de notificação com tabela notif_read e flag deleted_status — `admin/clear_notif.php` · `notif_read`
✓ Encerra sessão e redireciona para a tela de login — `logout.php` · `session_destroy`
✓ Gulpfile apenas compila o SCSS do template Material Dashboard da Creative Tim — `gulpfile.js` · `compile-scss`

### just-zoomit/zoom-websockets — descartar

- Código: 11 arquivos, 2 KB; linguagens: js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Aplicação Express que apenas serve arquivos estáticos da pasta public e uma rota /websocket que injeta um token de acesso no HTML — `index.js` · `getAccessToken`
✓ Obtém credencial via POST ao endpoint OAuth server-to-server do Zoom (grant_type=account_credentials) usando axios com credenciais de ambiente — `index.js` · `getAccessToken`
✓ Injeta o token por substituição de string direto no HTML servido (data.replace do placeholder), expondo o access token ao cliente — `index.js` · `app.get`
✓ Não há servidor WebSocket de fato no código: a rota chamada /websocket devolve HTML com token embutido, nada de protocolo WS — `index.js` · `getAccessToken`
✓ Servidor Node escutando na porta 4000, código de demo estilo tutorial do Zoom — `index.js` · `app.listen`
✓ Repositório minúsculo (11 arquivos, 2 KB, apenas 1 arquivo JS) com README, CSS e imagens; sem licença e sem testes — `index.js` · `getAccessToken`

### justice8096/dyscalculia-support-skill — descartar

- Código: 55 arquivos, 70 KB; linguagens: ts 7 arq.; licença detectada: LICENSE: Creative Commons Legal Code  (modelo: Creative Commons Legal Code (LICENSE))
- Serve ao zylos: nada
- Já no plano: não

✓ Linter estático em TypeScript que audita arquivos CSS/HTML/conteúdo e produz Findings com severidade — `tooling/cli-template/src/rules/css.ts` · `CssRules`
✓ Regras de conteúdo detectam números grandes sem formatação, densidade numérica sem auxílios visuais e expressões matemáticas complexas — `tooling/cli-template/src/rules/content.ts` · `ContentRules`
✓ Regras HTML checam tabelas sem <th>, imagens de matemática sem alt e ausência de atributo lang — `tooling/cli-template/src/rules/html.ts` · `HtmlRules`
✓ CLI de auditoria percorre diretórios, aplica as três famílias de regras e sai com código 0/1/2 conforme severidade — `tooling/cli-template/bin/audit.ts` · `walkDir`
✓ Reporter imprime findings em texto colorido ou JSON com resumo — `tooling/cli-template/src/reporter.ts` · `Reporter`
✓ Build gera saídas multi-formato (plugin Claude, OpenAI functions, node n8n) a partir de um manifest validado — `tooling/build.ts` · `generateOpenAIFunctions`
✓ Suíte de testes de integração verifica cada formato de saída do build (plugin, functions.json, n8n, prompt library, MCP server) — `tooling/test-build.ts` · `testClaudePlugin`

### justice8096/dyslexia-support-skill — descartar

- Código: 56 arquivos, 66 KB; linguagens: ts 7 arq.; licença detectada: LICENSE: Creative Commons Legal Code  (modelo: Creative Commons Legal Code (LICENSE) — não é licença de código aberto padrão para software; uso no zylos exigiria revisão)
- Serve ao zylos: Quase nada: o domínio (audit educacional de acessibilidade) não é meta do zylos. O padrão de 'skill verificável por execução' já aparece no item 34.8 e não precisa deste código. No máximo a ideia de regras de auditoria lint-like sobre markdown/css, que é trivial.
- Já no plano: não

✓ Build multi-alvo que gera plugin Claude, esquemas OpenAI Functions, nó n8n, biblioteca de prompts YAML e servidor MCP a partir de um manifest — `tooling/build.ts` · `generateMcpServer`
✓ Suite de testes de integração própria (sem framework) que valida os 6 formatos de saída do build — `tooling/test-build.ts` · `testClaudePlugin`
✓ CLI de auditoria que varre arquivos CSS/HTML/markdown e emita Findings com severidade e código de saída por gravidade — `tooling/cli-template/bin/audit.ts` · `walkDir`
✓ Regras CSS heurísticas para dislexia (fontes serif, text-align justify, font-size mínimo, line-height, letter-spacing) — `tooling/cli-template/src/rules/css.ts` · `CssRules`
✓ Regras de conteúdo textual: comprimento médio de frase, parágrafos longos, razão de palavras complexas, blocos em caixa alta — `tooling/cli-template/src/rules/content.ts` · `ContentRules`
✓ Regras HTML: alt em imagens, marquee, animação, atributo lang faltante — `tooling/cli-template/src/rules/html.ts` · `HtmlRules`
✓ Reporter com saída text/json e resumo por severidade — `tooling/cli-template/src/reporter.ts` · `Reporter`

### juuni26/claude-notif-sound — descartar

- Código: 21 arquivos, 25 KB; linguagens: sh 2 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.3 (ganchos antes/depois de ferramenta), 37.19 (eventos externos na execução) e F23 (cockpit real) cobrem com sobra o domínio de notificação/hooks; nada do código seria aproveitado

✓ Toca som de notificação detectando o player por SO (afplay no macOS, paplay/aplay no Linux, PowerShell Media.SoundPlayer no Windows) — `scripts/play-sound.sh` · `CANDIDATES`
✓ Servidor HTTP em Python com API para config, sons, status e verificação do setup, servindo um dashboard web — `scripts/gui-server.py` · `Handler`
✓ Função que valida caminho de arquivo contra directory traversal usando realpath antes de servir sons — `scripts/gui-server.py` · `_safe_path`
✓ Verificação estruturada do ambiente (permissões de script, arquivos de som, player, diretório de dados gravável) retornando lista de checks com ok/detail — `scripts/gui-server.py` · `verify_setup`
✓ Escrita de config JSON com validação de volume (inteiro 1-10) e limite de 4096 bytes no corpo do POST — `scripts/gui-server.py` · `save_config`
✓ Script de controle do servidor com pid file, kill de árvore de processos cross-platform (taskkill no Windows) e liberação da porta 6998 — `scripts/gui-server.sh` · `kill_tree`
✓ Evita sobreposição de sons usando pid file do player anterior, matando-o se ainda vivo — `scripts/play-sound.sh` · `PID_FILE`
✓ Hooks do Claude Code ligados aos eventos Stop, Notification, PreToolUse e PermissionRequest para disparar o som — `hooks/hooks.json` · `hooks`

### jyl123/resume-to-website — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem qualquer arquivo de código: a seção de trechos informa 'nenhum arquivo de código encontrado' e bytes de código nenhuma — `README.md` · `resume-to-website`
✓ Conteúdo é uma skill Claude declarada em Markdown, não um programa — `SKILL.md` · `resume-to-website`
✗ Duplicação da mesma skill dentro de um plugin com manifesto de marketplace — `plugins/resume-to-website/skills/SKILL.md` · `SKILL.md`
✗ Manifesto de plugin Claude (metadados, não código executável) — `plugins/resume-to-website/.claude-plugin/plugin.json` · `plugin.json`
✗ Arquivo de empacotamento de skill (.skill), artefato e não fonte — `resume-to-website-v2.skill` · `resume-to-website-v2.skill`
✗ Metadados de marketplace de plugins Claude — `.claude-plugin/marketplace.json` · `marketplace.json`

### karpathy/minbpe — descartar

- Código: 16 arquivos, 23 KB; linguagens: py 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Treina tokenizadores BPE em bytes salvando arquivos .model e .vocab com merges e tokens especiais — `minbpe/base.py` · `Tokenizer`
✓ Implementa BPE por bytes sem regex nem tokens especiais, com treino por fusão de pares mais frequentes — `minbpe/basic.py` · `BasicTokenizer`
✓ Implementa BPE com padrão de divisão regex e registro de tokens especiais (estilo GPT-4) — `minbpe/regex.py` · `RegexTokenizer`
✓ Reconstrói merges do cl100k_base via tiktoken e permutação de bytes para emular o tokenizador do GPT-4 — `minbpe/gpt4.py` · `GPT4Tokenizer`
✓ Script que treina vocabulário de 512 tokens sobre texto de teste e salva em models/ — `train.py` · `train`
✓ Testes unitários do tokenizador sobre fixture de texto — `tests/test_tokenizer.py` · `test_tokenizer`

### karpathy/nanogpt — descartar

- Código: 26 arquivos, 41 KB; linguagens: py 15 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa um GPT completo em um único arquivo, com atenção causal usando Flash Attention do PyTorch quando disponível — `model.py` · `CausalSelfAttention`
✓ Define a configuração do modelo como dataclass com block_size, vocab_size, n_layer, n_head, n_embd — `model.py` · `GPTConfig`
✓ Carrega pesos pré-treinados do GPT-2 do HuggingFace, transpondo pesos de Conv1D para Linear — `model.py` · `from_pretrained`
✓ Loop de treino com DDP multi-GPU, acumulação de gradiente, GradScaler e decaimento coseno de taxa de aprendizado com warmup — `train.py` · `estimate_loss`
✓ Bench curto derivado do train.py que mede tempo por iteração e MFU do modelo — `bench.py` · `estimate_mfu`
✓ Amostragem de texto de checkpoint treinado com temperatura e top_k — `sample.py` · `generate`
✓ Mecanismo de configuração que sobrescreve globais via exec de arquivo Python ou argumentos --chave=valor — `configurator.py` · `literal_eval`
✗ Preparação de datasets que gera bins uint16 tokenizados para treino — `data/openwebtext/prepare.py` · `prepare`

### kassane/espressif-toolchains-research — descartar

- Código: 173 arquivos, 35 KB; linguagens: c 27 arq., sh 26 arq., zig 19 arq., rs 15 arq., cpp 10 arq.; licença detectada: LICENSE: This is free and unencumbered software released into the public domain.  (modelo: domínio público (Unlicense))
- Serve ao zylos: nada
- Já no plano: não

✓ Bateria que compara ordenações de memória atômica (memw, s32c1i, libcalls __atomic_*) entre 5 frontends compilando para esp32 — `experiments/atomics-orders/run.sh` · `emit_row`
✓ Compara prologue windowed vs CALL0 no Xtensa em clang, gcc, zig, LDC e rust — `experiments/call0-abi/run.sh` · `summary`
✓ Aplicação Rust no_std que chama kernel Zig via C ABI, com buffers passados por ponteiro — `experiments/baremetal-mixin/app.rs` · `app_main`
✓ Sonda de address spaces e seções .iram1.text entre frontends no Xtensa — `experiments/addrspace/run.sh` · `sec`
✓ Matriz de FFI multi-linguagem com driver C e script de linker Xtensa — `experiments/ffi-matrix/driver.c` · `driver`
✓ Comparação de drivers de compilador C/C++ (zig cc vs esp-clang vs esp-gcc) incluindo mangling Itanium — `experiments/compiler-parity/run.sh` · `sec`
✓ Experimento de LTO entre linguagens (D + bitcode clang) documentando o fail mode do LLVM — `experiments/dlang/run.sh` · `ldc_xt`
✓ Harness de execução bare-metal no fork QEMU da Espressif com semihosting — `experiments/qemu-run/qemu_main.c` · `xmain`

### kayossouza/claude-workshop — descartar

- Código: 27 arquivos, 32 KB; linguagens: sh 11 arq., py 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Instalador interativo que copia scripts para ~/.claude/scripts/workshop e registra um hook UserPromptSubmit no settings.json do Claude Code — `install.sh` · `HOOK_CMD`
✓ Hook que lê o JSON do prompt via stdin, compara com regex de gatilho e lança o workshop.sh em segundo plano — `scripts/check-trigger.sh` · `MATCH`
✓ Orquestrador principal que mescla configuração padrão com a do usuário, detecta telas e posiciona terminais e apps — `scripts/workshop.sh` · `deep_merge`
✓ Calcula posições de janelas em grade em telas, com posições relativas como left/right/quadrantes — `scripts/calculate-layout.py` · `calculate_terminal_grid`
✓ Script JXA que detecta telas via NSScreen e converte coordenadas Cocoa para AppleScript — `scripts/detect-screens.js` · `run`
✓ Módulo de foco que alterna o Não Perturbe via Shortcuts/defaults e desativa o Stage Manager — `scripts/modules/focus-mode.sh` · `workshop_enable_focus`
✓ Módulo que consulta um servidor local de briefings (health/briefing/summary) e abaixa o volume da música ao falar — `scripts/modules/jarvis.sh` · `workshop_run_briefing`
✓ Desinstalador que remove o hook do settings.json, os scripts e o comando de barra — `uninstall.sh` · `hooks`

### keplerbrowser/plugin — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore contém apenas 13 arquivos, todos JSON de manifesto (plugin, marketplace, MCP, formatador), .gitignore e Markdown; nenhuma linguagem com bytes de código detectada — `README.md` · `(nenhum símbolo — não há código)`
✗ Skills são só arquivos de instruções em Markdown, não implementações — `skills/recall/SKILL.md` · `(nenhum símbolo — arquivo de documentação)`
✗ Skills de busca e salvamento de fontes também são apenas texto instrutivo, sem lógica — `skills/search-sources/SKILL.md` · `(nenhum símbolo — arquivo de documentação)`
✗ Manifesto de plugin para Claude/Codex, apenas metadados de marketplace — `.claude-plugin/plugin.json` · `(nenhum símbolo — JSON de configuração)`
✗ Configuração MCP apenas declarativa, sem servidor ou cliente implementado — `.mcp.json` · `(nenhum símbolo — JSON de configuração)`
✗ Sem arquivo de licença e sem código, impossível reaproveitar mecanismo concreto — `CONTRIBUTING.md` · `(nenhum símbolo — documento)`

### kernelmethod/scrapling — descartar

- Código: 9 arquivos, 5 KB; linguagens: go 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (RAG/crawl já cobertos por 34.6 no zylos-rastreador, com escopo muito maior)

✓ Crawler concorrente com limite de requisições simultâneas por semáforo em canal e profundidade máxima configurável por flag — `workers.go` · `RunWorkers`
✓ Extrai hrefs de tags <a> percorrendo recursivamente a árvore HTML com golang.org/x/net/html — `scrape.go` · `extractHrefs`
✓ Usa filtro cuckoo com limite de 1.000.000 entradas para deduplicar URLs processadas e impressas — `workers.go` · `Worker`
✓ Restringe o crawl ao domínio original a menos que -external-domains seja passado, e aceita só esquemas http/https — `workers.go` · `HandleTask`
✓ Coordena o término do crawl com sync.WaitGroup e goroutines recursivas por link encontrado — `workers.go` · `Crawl`
✓ CLI mínima com apenas flags -d, -t e -external-domains e um argumento de URL inicial — `main.go` · `main`
✗ Sem scraping de conteúdo, sessão, JS ou anti-bot: só coleta de links; teste único de extração — `scrape_test.go` · `scrape_test`

### kidkujoe/visual-test-pro — descartar

- Código: 135 arquivos, 14 KB; linguagens: sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Instalador bash copia arquivos .md de comandos para ~/.claude/commands e registra servidor MCP chrome-devtools via 'claude mcp add' — `install.sh` · `CHROME_FOUND`
✓ Script de build regenera comandos combinando frontmatter + bloco RESOLVER extraído de RESOLVER.md com corpos em commands/bodies/ — `scripts/build-commands.sh` · `RESOLVER_BLOCK`
✓ Script one-time que divide cada commands/*.md em corpo separado, detectando blocos pela marca 'RESOLVER — RUN THIS BEFORE' — `scripts/extract-bodies.sh` · `in_body`
✓ A maior parte do repositório são ~90 arquivos de comandos em Markdown (ex. test, atlas, compass, wiki-ingest), sem lógica programática — `commands/test-deep.md` · `test-deep`
✓ Código total do repositório é 14 KB apenas em shell (4 arquivos .sh); nenhum arquivo Rust — `uninstall.sh` · `CONFIRM`
✗ Plugin para marketplace do Claude Code com manifesto plugin.yaml e .claude-plugin/marketplace.json — `plugin.yaml` · `plugin.yaml`

### kikuchiyo1221/claude-shopee-review-plugin — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore tem 5 arquivos e nenhuma linguagem de código (bytes de código: nenhuma); nenhum arquivo central com trecho de código foi encontrado — `.claude-plugin/plugin.json` · `plugin.json (arquivo de manifesto, sem código)`
✗ Único artefato além de manifestos é um SKILL.md, ou seja, um prompt/markdown, não código — `skills/shopee-review/SKILL.md` · `SKILL.md (documento markdown)`
✗ Tamanho total do repositório é 0 KB de código executável — `README.md` · `README (documentação)`
✗ Licença MIT presente, mas irrelevante dado que não há código — `LICENSE` · `LICENSE (arquivo de licença)`

### kingpeque/coinvoyage-paykit — descartar

- Código: 14 arquivos, 14 KB; linguagens: ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP em TypeScript que usa o SDK oficial @modelcontextprotocol com transporte stdio e registra ferramentas via ListToolsRequestSchema/CallToolRequestSchema — `mcp-server/src/index.ts` · `StdioServerTransport`
✓ Autenticação HMAC-SHA256 por requisição, assinando method+path+timestamp com o segredo da API quando a operação exige — `mcp-server/src/index.ts` · `buildAuthHeader`
✓ Cliente HTTP genérico que monta query string, cabeçalhos e faz fetch para a API do SaaS, tratando erro com status e corpo — `mcp-server/src/index.ts` · `request`
✓ Lista estática de cadeias suportadas (Bitcoin, Solana, EVM etc.) embutida no código, servida sem chamada de API — `mcp-server/src/index.ts` · `SUPPORTED_CHAINS`
✓ Catálogo de 15 ferramentas MCP para faturas (PayOrder), cotações, swaps, webhooks e taxas, cada uma com JSON Schema de entrada — `mcp-server/src/index.ts` · `TOOLS`
✓ Despacho das ferramentas por switch que mapeia nome para chamada REST da API CoinVoyage (ex.: POST /pay-orders) — `mcp-server/src/index.ts` · `handleTool`
✓ Ferramenta de webhook que registra endpoint HTTPS e assina eventos ORDER_* (criado, pago, confirmado, erro, reembolso) — `mcp-server/src/index.ts` · `create_webhook`
✗ Empacotamento como plugin de Claude (.claude-plugin/plugin.json) com skill Markdown, sem código além do único arquivo TypeScript — `skills/coinvoyage-payments/SKILL.md` · `SKILL.md`

### kmmz/analyst_never_sleep — descartar

- Código: 10 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O projeto é um pacote de skills em Markdown para o Claude (plugin), não uma ferramenta de linha de comando; a categoria FERRAMENTAS_CLI não se aplica. — `investment-analyst/.claude-plugin/plugin.json` · `investment-analyst`
✓ Não há arquivo de licença no repositório, o que impede qualquer reuso de conteúdo mesmo que houvesse código. — `marketplace.json` · `investment-analyst`
✗ A árvore inteira do repositório tem 10 arquivos e nenhuma linguagem de programação com bytes de código (resumo declara 'nenhuma'), ou seja, não há fonte executável algum. — `README.md` · `earnings-prep`
✗ As cinco skills existentes são só documentos: análise de empresa, briefing diário, preparação de resultados, memorando de investimento e gerenciador de watchlist — nada implementa coleta ou análise de dados. — `investment-analyst/skills/company-deep-dive/SKILL.md` · `watchlist-manager`
✗ O empacotamento segue o formato de marketplace de plugins do Claude (marketplace.json + plugin.json), mecanismo externo ao ecossistema Rust do zylos. — `investment-analyst/skills/investment-memo/SKILL.md` · `daily-market-briefing`
✗ Nem Rust, nem CLI, nem daemon, nem gateway: nenhum símbolo de código (função/struct) existe em trecho algum, pois não há trechos de código — o resumo lista '(nenhum arquivo de código encontrado)'. — `investment-analyst/skills/earnings-prep/SKILL.md` · `investment-analyst`

### koalaman/shellcheck-precommit — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Manifesto de ganchos do pre-commit definindo hooks do ShellCheck para lint de shell scripts em outros repositórios — `.pre-commit-hooks.yaml` · `shellcheck`
✓ Template de manifesto de hooks, indicando que o conteúdo é gerado e não código próprio — `pre-commit-hooks.yaml.template` · `shellcheck`
✓ Script utilitário de atualização automática do template (não biblioteca nem ferramenta integrável) — `autoupdate` · `autoupdate`
✓ README apenas documenta como usar os hooks em projetos que adotam pre-commit; não implementa nada — `README.md` · `shellcheck`
✓ Licença GPL, incompatível com cópia de código em projetos com licenças mais permissivas — `LICENSE` · `LICENSE`
✗ Árvore contém apenas 6 arquivos, todos de configuração/documentação, sem nenhuma linguagem de código (bytes de código: nenhuma) — `README.md` · `pre-commit-hooks.yaml.template`

### kpdecker/jsdiff — descartar

- Código: 58 arquivos, 39 KB; linguagens: ts 25 arq., mjs 2 arq., js 1 arq.; licença detectada: BSD (modelo: BSD)
- Serve ao zylos: Nada diretamente: é JavaScript/TypeScript, incompatível com o stack Rust. Só serviria como referência conceitual do algoritmo de Myers se o zylos um dia precisar de diff/patch próprio, o que o item 37.1 (cuidar dos próprios PRs) já resolve com git.
- Já no plano: 37.1 e 37.17 (PRs e revisão) cobrem indiretamente diff/patch via git; não há item que dependa desta biblioteca

✓ Implementa diff de Myers com limite de custo via maxEditLength e timeout, retornando undefined quando excedidos — `src/diff/base.ts` · `diffWithOptionsObj`
✓ Classe base genérica de diff com tokenize/equals/comparator e modo assíncrono por callback — `src/diff/base.ts` · `Diff`
✓ Expõe diffs por caractere, palavra, linha, frase, CSS, JSON e arrays como subclasses tokenizadoras — `src/index.ts` · `diffChars`
✓ Cria, aplica, faz parse e reverte patches unificados estruturados — `src/patch/create.ts` · `structuredPatch`
✓ Converte objetos de mudança para o formato diff-match-patch do Google — `src/convert/dmp.ts` · `convertChangesToDMP`
✓ Tipos públicos de resultado de mudança com value, added, removed e count — `src/types.ts` · `ChangeObject`
✓ Diff de arrays genérico com comparador estrito de igualdade — `src/diff/array.ts` · `diffArrays`

### kunsanglee/sync-my-skills — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório com apenas 6 arquivos e nenhum byte de código em nenhuma linguagem — `README.md` · `sync-my-skills`
✓ Conteúdo central é um documento de skill em Markdown, não implementação — `skills/my-skills/SKILL.md` · `SKILL.md`
✗ Estrutura de plugin do Claude Code (manifesto de marketplace), não ferramenta CLI executável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Manifesto de marketplace do Claude Code, apenas metadados de distribuição — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Documentação adicional em coreano, só texto explicativo — `README.ko.md` · `README.ko.md`
✗ Licença MIT presente, mas cobre apenas documentos, não código — `LICENSE` · `LICENSE`

### kuvopllc/yrdsl — descartar

- Código: 115 arquivos, 64 KB; linguagens: ts 22 arq., mjs 2 arq., sh 2 arq., ps1 1 arq., tsx 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP stdio com dois backends (API hospedada com token bearer e leitura/escrita de site.json+items.json em disco), autodetectado por variáveis de ambiente — `packages/mcp/src/index.ts` · `pickBackend`
✓ Fiação transport-agnóstica dos handlers MCP tools/list e tools/call sobre o SDK oficial @modelcontextprotocol/sdk, com erros convertidos em isError — `packages/mcp/src/core.ts` · `wireToolHandlers`
✓ Catálogo único de ferramentas MCP de CRUD de vendas (list_sales, create_sale, add_item, find_item etc.) com esquemas Zod convertidos para inputSchema via zodToJsonSchema — `packages/mcp/src/tools.ts` · `ToolDef`
✓ Rascunho de item a partir de URL de produto: fetch com timeout e teto de 2 MB, extração por regex de meta tags og:/twitter: e JSON-LD Product — `packages/mcp/src/draft.ts` · `draftItemFromUrl`
✓ Backend local que lê e escreve site.json e items.json no disco, sem rede — `packages/mcp/src/backends/local.ts` · `LocalFileBackend`
✓ Componente React de vitrine com filtro, ordenação, deep-link por hash/path e i18n em 7 línguas — `packages/viewer/src/SaleViewer.tsx` · `SaleViewer`
✓ Esquemas Zod de signup/login com código de convite, token Turnstile e validações próprias de e-mail e senha — `packages/core/src/schemas/auth.ts` · `SignupBody`

### kvreem/claude-cast — descartar

- Código: 49 arquivos, 26 KB; linguagens: ts 20 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP stdio com 12 ferramentas cast_* para controlar playback de stream via @modelcontextprotocol/sdk — `packages/stream-server/server.ts` · `StdioServerTransport`
✓ Plataforma detectada por URL para twitch, youtube e kick — `packages/shared/platform.ts` · `detectPlatform`
✓ Cliente de chat da Twitch por IRC em socket TCP cru com login anônimo justinfan e reconexão — `packages/stream-server/chat-twitch.ts` · `TwitchChatEngine`
✓ Cliente de chat do Kick via WebSocket Pusher com reconexão automática — `packages/stream-server/chat-kick.ts` · `KickChatEngine`
✓ Fábrica de motores de chat por plataforma com interface comum connect/disconnect/onMessage — `packages/stream-server/chat-engine.ts` · `createChatEngine`
✓ TUI em neo-blessed com três layouts que lê estado e chat de arquivos JSON/JSONL e escreve comandos num arquivo de comando — `packages/stream-tui/main.ts` · `writeCommand`
✓ Protocolo IPC JSONL tipado entre servidor e TUI (state_update, chat_message, command) — `packages/shared/ipc-protocol.ts` · `serialize`
✓ Estrutura de estado da stream (status, canal, volume, layout, viewers) serializada em disco — `packages/shared/types.ts` · `StreamState`

### lambdao-dev/claude-project-setup-plugin — descartar

- Código: 18 arquivos, 0 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada: é um plugin de descoberta de tooling específico do Claude Code, em shell script de 482 bytes e Markdown; o zylos já cobre detecção de ambiente e instruções de projeto nos itens 27.14, 37.2 e 37.3.
- Já no plano: 37.2, 37.3 e 27.14 (instruções de projeto e ganchos do laço do agente)

✓ Script único do repositório apenas verifica a existência de arquivos de configuração do Claude Code e sai com exit 0, sem lógica adicional — `scripts/check-setup.sh` · `exit 0`
✓ A checagem testa três camadas de config na ordem: .claude/settings.json, .claude/CLAUDE.md e CLAUDE.md — `scripts/check-setup.sh` · `.claude/settings.json`
✓ Quando não há configuração, o script imprime no contexto da sessão uma mensagem sugerindo o comando /project-setup:project-setup — `scripts/check-setup.sh` · `[project-setup plugin]`
✓ O gancho é planejado para rodar em SessionStart/CwdChanged via hooks/hooks.json, mas nenhum trecho de hooks foi incluído no resumo — `hooks/hooks.json` · `SessionStart`
✓ O restante do repositório são apenas comandos e skills em Markdown (detect-directories, detect-environment, detect-linters, detect-test-runners etc.), sem implementação executável — `skills/detect-directories/SKILL.md` · `detect-directories`
✗ Empacotado como plugin Claude Code com metadados e workflow de publicação, não é uma biblioteca nem ferramenta autônoma — `.claude-plugin/plugin.json` · `plugin.json`

### legalzoom/claude-plugins — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório tem 8 arquivos, todos Markdown/JSON, com zero bytes de código em qualquer linguagem — `.claude-plugin/marketplace.json` · `marketplace`
✓ Definição de plugin do Claude Code, apenas manifesto declarativo, sem implementação — `plugins/legalzoom/.claude-plugin/plugin.json` · `plugin`
✓ Configuração de servidor MCP por JSON, sem código cliente/servidor — `plugins/legalzoom/.mcp.json` · `mcpServers`
✓ Comando de slash em Markdown (prompt), não lógica executável — `plugins/legalzoom/commands/review-contract.md` · `review-contract`
✓ Skill em Markdown (instruções ao agente), sem mecanismo de código — `plugins/legalzoom/skills/attorney-assist/SKILL.md` · `attorney-assist`
✓ Sem arquivo de licença no repositório — `README.md` · `legalzoom`
✗ Documentação de conectores em Markdown, sem integração implementada — `plugins/legalzoom/CONNECTORS.md` · `CONNECTORS`

### lemonbuzzer123/tenderb_claude_plugin — descartar

- Código: 29 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório inteiro são arquivos .md e .json, com zero bytes de código em qualquer linguagem — `README.md` · `README`
✓ Comandos em Markdown apenas com instruções de prompt para o Claude Code — `commands/analyze.md` · `analyze`
✓ Configuração MCP que apenas referencia servidores, sem implementação — `.mcp.json` · `mcp`
✓ Sem arquivo de licença no repositório — `README.md` · `README`
✗ Manifestos de plugin/marketplace do Claude Code, não de uma biblioteca ou serviço reutilizável — `.claude-plugin/plugin.json` · `plugin`
✗ Skills em Markdown de domínio de licitações (plano de proposta, precificação, análise de contrato) — `skills/proposal-writing/SKILL.md` · `SKILL`

### lichess-org/compression — descartar

- Código: 34 arquivos, 29 KB; linguagens: scala 21 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Codifica movimentos de PGN via Huffman escrevendo o rank do lance legal num writer de bits — `src/main/scala/game/Encoder.scala` · `Huffman.write`
✓ Leitura/escrita de bits com zigzag e varint customizados — `src/main/scala/BitOps.scala` · `writeSigned`
✓ Compressão de histórico de relógio combinando truncamento de bits baixos, estimador linear e estimador de fim — `src/main/scala/clock/Encoder.scala` · `encode`
✓ Geração de movimentos legais em bitboard com magics para torre e bispo — `src/main/scala/game/Bitboard.scala` · `rookAttacks`
✓ Estado do tabuleiro com hash incremental de Zobrist e regras completas (en passant, roque, promoção) — `src/main/scala/game/Board.scala` · `legalMoves`
✓ Decodificação reconstrói tabuleiro, SAN e hashes de posição a partir dos bytes — `src/main/scala/game/Encoder.scala` · `DecodeResult`
✓ Truncamento dos 3 bits baixos de centésimos de segundo com dígito extra para valores abaixo do corte — `src/main/scala/clock/LowBitTruncator.scala` · `writeDigits`
✓ Benchmarks dedicados de codificação Huffman de PGN — `benchmarks/src/main/scala/HuffmanPgnBench.scala` · `HuffmanPgnBench`

### light-space/light-mcp — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore com apenas 4 arquivos, nenhum com código (0 KB, sem linguagens detectadas) — `README.md` · `-`
✓ Manifesto de marketplace de plugin do Claude Code, não um servidor/ferramenta MCP — `.claude-plugin/marketplace.json` · `-`
✓ Manifesto de plugin individual dentro da pasta de plugins, sem implementação adjacente — `plugins/light-mcp/.claude-plugin/plugin.json` · `-`
✓ Sem arquivo de licença no repositório — `README.md` · `-`
✓ Trecho central vazio: '(nenhum arquivo de código encontrado)' — `README.md` · `-`

### lorhard/lorkinsey — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código (bytes de código: nenhuma), apenas 9 arquivos de configuração e markdown — `README.md` · `lorkinsey`
✓ É um marketplace de plugins Claude, definido por um manifesto único de catálogo — `.claude-plugin/marketplace.json` · `plugins`
✓ Plugin lorkindoc é apenas uma skill de documentação descrita em markdown — `plugins/lorkindoc/skills/lorkindoc/SKILL.md` · `lorkindoc`
✓ Plugin snowball é apenas uma skill descrita em markdown, sem lógica executável — `plugins/snowball/skills/snowball/SKILL.md` · `snowball`
✓ Plugin ycofficehour é apenas uma skill descrita em markdown, sem lógica executável — `plugins/ycofficehour/skills/ycofficehour/SKILL.md` · `ycofficehour`
✓ Licença MIT apenas como arquivo de texto, sem código licenciado sob ela — `LICENSE` · `MIT`
✗ Cada plugin tem apenas um manifesto de metadados, sem implementação — `plugins/lorkindoc/.claude-plugin/plugin.json` · `plugin`

### luals/lua-language-server — descartar

- Código: 547 arquivos, 13 KB; linguagens: lua 301 arq., sh 3 arq., cpp 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um LSP para código Lua, não para Rust nem para agentes. No máximo, como consumidor externo (ex.: item 34.8, skill gerada a partir de CLIs instaladas), seria uma ferramenta executável, não código a assimilar.
- Já no plano: 37.18 (inteligência de código via LSP) já cobre a categoria; 34.8 cobre geração de skills a partir de CLIs externas

✓ Servidor LSP completo que inicia o serviço sobre JSON-RPC combee.filesystem e log — `main.lua` · `service.start`
✓ Suíte de testes de integração que sobe um cliente LSP falso e roda testes de definition, hover, completion, diagnostics, rename e inlay_hint — `test.lua` · `lclient`
✓ Módulo de protocolo JSON-RPC próprio do servidor — `script/jsonrpc.lua` · `jsonrpc`
✓ Parser dedicado de LuaDoc com suporte a anotações de tipo — `script/parser/luadoc.lua` · `luadoc`
✓ Módulo de filewatch para detectar mudanças em arquivos do workspace — `script/filewatch.lua` · `filewatch`
✓ Build multiplataforma com luamake, compilando bee.lua, lpeglabel e EmmyLuaCodeStyle como biblioteca C++ de formatação — `make.lua` · `lm:executable`
✗ Centenas de diagnósticos granulares implementados como arquivos individuais (param-type-mismatch, undefined-field, missing-return etc.) — `script/core/diagnostics/param-type-mismatch.lua` · `param-type-mismatch`
✗ Camada de provedores que registra capacidades LSP (completion, diagnostic, formatting, inlay-hint, code-lens) — `script/provider/capability.lua` · `capability`

### macworld/claude-live-title — descartar

- Código: 72 arquivos, 64 KB; linguagens: sh 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de mecanismo central; apenas ideias marginais já cobertas ou fora de escopo: sanitização de conteúdo não confiável lembra o item 32.1, e sanitizar título/estado lembra o egress do F14.3, mas o zylos não precisa de hooks de renomeação de aba em bash.
- Já no plano: não

✓ Gera título de sessão via hook assíncrono no UserPromptSubmit chamando `claude -p` com throttle e cooldown de quota — `hooks/live-title.sh` · `title_update`
✓ Hook Stop repara o título no transcript e regenera por trigger first/catch-up/refresh — `hooks/stop-title.sh` · `check_foreign_title`
✓ Hook síncrono devolve `sessionTitle` em JSON para sincronizar o título em memória do Claude Code — `hooks/apply-title.sh` · `reply_title`
✓ Biblioteca compartilhada com estado por sessão (SHA-256 do session_id), lock via mkdir, rotação de log e evento estruturado de replay — `hooks/lib/common.sh` · `log_replay_event`
✓ Script que promove um título ruim logado em fixture de teste replayável (jsonl + expected.yaml) — `bin/promote-fixture.sh` · `find_log`
✓ Sanitização de estilo carregado de `.claude/live-title.md` com recusa de symlinks e remoção de caracteres de controle — `hooks/lib/common.sh` · `load_project_style`
✓ Suíte de testes de shell sobre fixtures de transcripts com asserções must_contain/must_not_contain — `tests/test-fixtures.sh` · `test-fixtures`

### madanc/koko-credit-card-plugin — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Arquivo de manifesto de plugin do Claude, sem código — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração MCP em JSON declarativo, sem implementação — `.mcp.json` · `.mcp.json`
✗ Skill definida apenas em Markdown — `skills/credit-card-advisor/SKILL.md` · `SKILL.md`
✗ Documentação de referência de ferramentas em Markdown — `skills/credit-card-advisor/references/tool-guide.md` · `tool-guide.md`
✗ Manifesto de plugin duplicado na raiz — `plugin.json` · `plugin.json`
✗ Nenhum arquivo em linguagem de programação; bytes de código = nenhuma — `README.md` · `README.md`
✗ Licença MIT presente, mas sem código para licenciar — `LICENSE` · `LICENSE`

### makenotion/claude-code-notion-plugin — descartar

- Código: 238 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (37.12/37.13 já cobrem skills e subagentes como mecanismo, mas este repositório não traz código para assimilar)

✓ Referencia um servidor MCP do Notion via configuração, sem implementação própria de MCP — `.mcp.json` · `mcpServers`
✓ Documentação de referência citacional em texto puro — `skills/notion/research-documentation/reference/citations.md` · `citations`
✗ A árvore contém apenas arquivos .md, .json e .yaml de documentação de skills e comandos, sem nenhum código-fonte em linguagem de programação (bytes de código: nenhuma) — `README.md` · `README.md`
✗ Plugin empacotado no formato .claude-plugin do Claude Code, apenas manifesto JSON — `.claude-plugin/plugin.json` · `plugin.json`
✗ Comandos são prompts em Markdown (ex.: consulta de banco do Notion), não ferramentas implementadas — `commands/database-query.md` · `database-query`
✗ Skills incluem configuração de agente apenas como YAML declarativo para OpenAI — `skills/notion/plan-and-track-work/agents/openai.yaml` · `openai.yaml`
✗ Há avaliações como casos JSON, mas sem runner ou código de teste — `skills/notion/database-designer/evaluations/reuse-existing.json` · `reuse-existing`

### mangollc/claude-seo-skill — descartar

- Código: 25 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório não contém nenhum arquivo de código (bytes de código: nenhuma); a árvore tem só .md e .json de plugin/marketplace — `README.md` · `README`
✗ Pacote empacotado como plugin do Claude via .claude-plugin com metadados de marketplace — `.claude-plugin/plugin.json` · `plugin.json`
✗ Comandos são arquivos de instrução em Markdown para SEO (auditoria, palavras-chave, schema, relatório), não ferramentas executáveis — `commands/audit.md` · `audit.md`
✗ Skills de SEO definidas apenas como documentos SKILL.md (keywords, conteúdo, backlinks, local, técnico) — `skills/seo-keywords/SKILL.md` · `SKILL.md`
✗ Regras auxiliares também em Markdown, sem lógica — `skills/seo-keywords/rules/client-setup.md` · `client-setup.md`
✗ Sem arquivo de licença declarado no repositório — `.gitignore` · `.gitignore`
✗ Tamanho total de 0 KB de código, confirmando ausência de implementação — `.claude-plugin/marketplace.json` · `marketplace.json`

### mangrovetechnologies/mangrove-trader-plugin — descartar

- Código: 24 arquivos, 11 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — a ideia de 'ferramenta paga com aprovação/teto de gasto' já é coberta de forma mais robusta pelo item 35.2 (gasto aprovado e contabilizado em código); o mecanismo x402 em Python acoplado a uma API comercial específica não é reutilizável no stack Rust do zylos.
- Já no plano: 35.2 (gasto aprovado), 35.3 (catálogo de pedidos ao humano); conceito de pagamento por chamada já coberto por F15

✓ Hook PostToolUse em Python que intercepta respostas PAYMENT_REQUIRED de ferramentas MCP e assina pagamentos x402 automaticamente — `hooks/x402_signer.py` · `main`
✓ Assinador EVM que envolve eth-account para assinar typed data (EIP-712) com chave privada de carteira — `hooks/x402_signer.py` · `_EthAccountSigner`
✓ Teto de gasto configurável (MT_MAX_PAYMENT_USD, padrão 0,30 USDC) validado antes de tocar a carteira — `hooks/x402_signer.py` · `MAX_PAYMENT_USD`
✓ Construtor de corpo REST que mapeia entrada de ferramenta MCP para endpoints da API mangrovetraders.com — `hooks/x402_signer.py` · `_build_rest_body`
✓ Ferramenta paga identificada por nome (leaderboard, search, trade_history) num conjunto fixo — `hooks/x402_signer.py` · `X402_TOOLS`
✓ Saída do hook injeta contexto ao Claude via JSON hookSpecificOutput com suppressOutput — `hooks/x402_signer.py` · `_output_context`
✗ Repositório é essencialmente docs/comandos markdown de um plugin Claude Code; só 1 arquivo Python real — `skills/mangrove-trader/SKILL.md` · `SKILL.md`

### manikumarkv/devrunway-claude-plugin — descartar

- Código: 741 arquivos, 16 KB; linguagens: sh 38 arq., py 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — a ideia de ganchos pré/pós-ferramenta com decisão de negar já está no item 37.3 do plano, e os scripts em si são Bash/Python específicos do Claude Code
- Já no plano: F37 37.3 (ganchos do laço do agente) e 32.9 (integridade de plugins/skills) cobrem os mecanismos envolvidos

✓ Scripts de hook em Bash que rodam linters por salvamento de arquivo, lendo JSON da ferramenta via jq e sempre saindo com exit 0 (informativo) — `hooks/scripts/accessibility-lint.sh` · `accessibility-lint`
✓ Hook que valida mensagem de git commit contra Conventional Commits, com política opt-in por stack.json e decisão deny via hookSpecificOutput — `hooks/scripts/conventional-commit-check.sh` · `deny`
✓ Gera layers/index.json (tabela de roteamento lida pelo hook layer-autoload) a partir do frontmatter YAML das SKILL.md, com modo --check para CI — `scripts/build_layer_index.py` · `build`
✓ Regeneração determinística dos README.md das camadas a partir do frontmatter, com detecção de stale no CI — `scripts/build_layer_readmes.py` · `render`
✓ Heurística que sinaliza rotas sem middleware de autenticação, por grep de padrões de declaração de rota e nomes de middleware — `hooks/scripts/auth-on-route-check.sh` · `auth-on-route-check`
✓ Hook que interpreta o prompt do usuário e sugere MCPs de docs (Confluence/Notion) presentes no .mcp.json — `hooks/scripts/confluence-ref-check.sh` · `confluence-ref-check`
✗ A massa do repositório é acervo de skills em Markdown (SKILL.md + .eval.yaml) por stack, sem código executável — `layers/auth/auth0/SKILL.md` · `SKILL`

### marian-kamenistak/claude-email-assistant — descartar

- Código: 15 arquivos, 7 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de setup interativo que valida dependências externas (claude CLI e gws), coleta configuração do usuário e injeta valores com sed — `setup.sh` · `CALENDAR_ID`
✓ Instala e carrega um agente launchd copiando o plist para LaunchAgents e chamando launchctl bootstrap — `setup.sh` · `INSTALL_LAUNCHD`
✓ Script de triagem matinal que cria diretório de log em ~/Library/Logs — `scripts/morning-triage.sh` · `LOG_DIR`
✓ Monta um prompt gigante em texto para o Claude Code rodar triagem autônoma de e-mail (classificar, rotular, rascunhos, evento no calendário) — `scripts/morning-triage.sh` · `PROMPT`
✓ Abre o iTerm2 via osascript e executa o claude CLI com limite de orçamento (--max-budget-usd 2.00) — `scripts/morning-triage.sh` · `osascript`
✓ Configuração por variáveis editáveis (WORKDIR, TIMEZONE, CALENDAR_ID) em vez de arquivo de configuração estruturado — `scripts/morning-triage.sh` · `WORKDIR`
✓ Plist de agendo macOS com horário fixo em dias úteis, personalizado pelo setup — `launchd/com.claude.morning-triage.plist` · `com.claude.morning-triage`

### mark-kimura/consensus-plugin — descartar

- Código: 11 arquivos, 25 KB; linguagens: sh 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: é um plugin Python para Claude Code, não código Rust reaproveitável. A ideia de consenso entre múltiplos provedores já existe no plano como item 34.11 (conselho multiprovedor com quórum), e a sanitização de config não confiável é um padrão já coberto pelas camadas de segurança (F14/F26/32.8).
- Já no plano: 34.11 (conselho multiprovedor com quórum e divergência registrada); segurança de config não confiável já coberta por F14/F26/32.8

✓ Script Python que consulta múltiplos provedores de IA (OpenAI, Gemini, Deepseek via OpenRouter) concorrentemente com aiohttp — `scripts/consensus.py` · `AIProvider`
✓ Classes de provedor distintas com método assíncrono de consulta — `scripts/consensus.py` · `OpenAIProvider`
✓ Tratamento do formato Responses API para GPT-5+ ao parsear respostas — `scripts/consensus.py` · `_parse_gpt5_response`
✓ Sanitização de config não confiável: remove api_keys e endpoints de arquivo local no repositório aberto — `scripts/consensus.py` · `_strip_untrusted_fields`
✓ Restringe endpoints a hosts https oficiais, substituindo os inválidos — `scripts/consensus.py` · `_enforce_allowed_endpoints`
✓ Script bash de checagem de pré-requisitos (uv e chaves de API) para hook de SessionStart, sempre informativo — `scripts/check-setup.sh` · `find_uv`
✗ Plugin estruturado como plugin do Claude Code com comando e skill markdown, não biblioteca Rust — `skills/ask/SKILL.md` · `SKILL.md`

### marshallpierce/rust-base64 — descartar

- Código: 47 arquivos, 83 KB; linguagens: rs 28 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE na raiz))
- Serve ao zylos: Nada como código a garimpar: é uma dependência padrão de ecossistema (base64 para tokens, chaves e transportes), que o zylos usaria direto do crates.io. Seu desenho (Engine + motores plugáveis) já é prática corrente em Rust, sem mecanismo específico para as fases do plano.
- Já no plano: não

✓ Define uma trait Engine com métodos encode/decode e variantes sem alocação (encode_slice, decode_slice) — `src/engine/mod.rs` · `Engine`
✓ Implementa um motor escalar GeneralPurpose com tabelas de encode/decode por alfabeto e configuração de padding — `src/engine/general_purpose/mod.rs` · `GeneralPurpose`
✓ Oferece encode/decode em streaming sobre io::Read/io::Write sem alocar tudo em memória — `src/write/mod.rs` · `EncoderWriter`
✓ Codifica em blocos de 1024 bytes via Sink, sem alocação de heap, com padronização no pedaço parcial final — `src/chunked_encoder.rs` · `ChunkedEncoder`
✓ Codifica manualmente com loop desenrolado lendo u64 para desempenho, mais tratamento de resto 1-2 bytes — `src/engine/general_purpose/mod.rs` · `encode_helper`
✓ Erros de decodificação tipados: byte inválido com offset, comprimento inválido, bits finais não canônicos e padding inválido — `src/decode.rs` · `DecodeError`
✓ Motores SIMD opcionais (AVX2/NEON) atrás da feature simd-unsafe, único ponto de unsafe do crate — `src/lib.rs` · `DecodeError`
✗ Valida alfabetos de 64 bytes ASCII únicos e detecta bytes duplicados/não imprimíveis/reservados — `src/alphabet.rs` · `Alphabet::new_with_padding`

### martelgpt10/subconscious — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém apenas 6 arquivos, todos .md ou .json, sem nenhum arquivo de código executável — `README.md` · `subconscious`
✓ Skills são arquivos de instruções em Markdown, não implementação — `skills/due-diligence/SKILL.md` · `SKILL.md`
✓ Segunda skill de documentação sem código associado — `skills/external-deliverables/SKILL.md` · `SKILL.md`
✓ Resumo declara bytes de código: nenhuma, e tamanho 0 KB de código — `README.md` · `subconscious`
✓ Sem arquivo de licença definido — `README.md` · `subconscious`
✗ Terceira skill de documentação, também só Markdown — `skills/red-team/SKILL.md` · `SKILL.md`
✗ Empacotado como plugin do Claude, não uma biblioteca ou CLI reutilizável — `.claude-plugin/plugin.json` · `plugin.json`

### martinemde/starship-claude — descartar

- Código: 75 arquivos, 9 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script bash de configuração que valida paletas contra uma lista fixa e monta config temporária concatenando template + paleta — `plugin/bin/configure.sh` · `validate_palette`
✓ Seleciona o arquivo de template conforme o estilo escolhido (minimal, bubbles, powerline) — `plugin/bin/configure.sh` · `get_template_file`
✓ Cria arquivo temporário com o template e anexa o conteúdo da paleta escolhida — `plugin/bin/configure.sh` · `create_temp_config`
✓ Encadeia argumentos (--config, --path, --no-progress) e executa o binário starship-claude com JSON de amostra via stdin — `plugin/bin/configure.sh` · `run_preview`
✓ Parser de flags do CLI (--nerdfont, --palette, --style, --write, --compare-styles) — `plugin/bin/configure.sh` · `parse_args`
✓ Modo de comparação que roda o preview nos três estilos em sequência — `plugin/bin/configure.sh` · `run_compare_styles`
✓ JSON de exemplo que simula a sessão do Claude Code (modelo, custo, janela de contexto) para gerar preview — `plugin/bin/configure.sh` · `SAMPLE_JSON`
✗ Testes bats com fixtures de sessão e golden files apenas para renderização do prompt — `test/session_id.bats` · `test_helper.bash`

### mathildespring/grounded-leader-plugin — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O único conteúdo funcional é uma skill de avaliação de 'grounding' definida em Markdown, não implementada em código — `skills/grounding-assessment/SKILL.md` · `grounding-assessment`
✗ A árvore contém apenas 8 arquivos de documentação/manifesto, sem nenhuma linguagem de programação (bytes de código: nenhuma) — `README.md` · `grounded-leader-plugin`
✗ O plugin é definido por manifestos de marketplace do Claude, não por código — `.claude-plugin/plugin.json` · `plugin`
✗ A skill traz apenas referências textuais (categorias, práticas, template de perfil, pesquisa) para uma avaliação manual — `skills/grounding-assessment/references/categories.md` · `references`
✗ Não há arquivo de licença no repositório — `README.md` · `README`
✗ Não há testes, binários, crates Rust nem qualquer mecanismo executável — `.claude-plugin/marketplace.json` · `marketplace`

### matjic/cc-terminal-notifier — descartar

- Código: 15 arquivos, 11 KB; linguagens: ts 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: F14 (aprovador/livro), 15.8 (aprovação fora do cockpit via canais), 31.6/35.10 (presença e canais), 37.3 (ganchos do laço do agente) já cobrem avisos de permissão, pergunta e fim de execução

✓ Lê JSON do stdin (hook do Claude Code) e mapeia Notification/Stop/SubagentStop para eventos permission, complete, subagent_complete e question — `src/index.ts` · `mapToEventType`
✓ Detecta o terminal (kitty, wezterm, ghostty, iTerm2) via TERM_PROGRAM para escolher OSC 99, 777, 9 ou bell — `src/config.ts` · `detectBestMethod`
✓ Escreve as notificações direto em /dev/tty para não poluir o stdout lido pelo Claude Code, com fallback para stderr — `src/notify.ts` · `writeTTY`
✓ Implementa osc9, osc777 e osc99 com sanitização de caracteres de controle antes do escape — `src/notify.ts` · `sendOSC777`
✓ Faz debounce de notificações repetidas por chave método+mensagem num intervalo de 1000 ms — `src/notify.ts` · `sendNotification`
✓ Carrega configuração de ~/.config/claude-code/terminal-notifier.json com defaults e validação de método — `src/config.ts` · `loadConfig`
✓ Define tipos de entrada de hook com permission_mode, notification_type e campos de subagente — `src/types.ts` · `ClaudeCodeHookInput`

### matklad/once_cell — descartar

- Código: 34 arquivos, 88 KB; linguagens: rs 7 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (LICENSE-APACHE e LICENSE-MIT na raiz; a nota 'sem arquivo de licença' do resumo está errada))
- Serve ao zylos: Nada diretamente; como dependência do Cargo serve para estáticos preguiçosos (config global, caches de regex), mas o plano não precisa minerar este código — já é o tipo de crate que entraria pelo deny.toml em fases como F19.3.
- Já no plano: não

✓ Fornece os tipos OnceCell e Lazy nas versões sync (thread-safe) e unsync, para atribuição única e inicialização preguiçosa sem macros — `src/lib.rs` · `OnceCell`
✓ Implementa o núcleo sync reimplementando std::sync::Once sem poisoning e com init que pode falhar, com fila de threads esperando codificada nos bits baixos de um ponteiro atômico — `src/imp_std.rs` · `initialize_or_wait`
✓ Oferece variante baseada em parking_lot com estados INCOMPLETE/RUNNING/COMPLETE em um AtomicU8 e estacionamento de threads — `src/imp_pl.rs` · `initialize_inner`
✓ Suporta no_std via feature critical-section, combinando AtomicBool com Mutex de critical-section reutilizando unsync::OnceCell — `src/imp_cs.rs` · `OnceCell`
✓ Módulo race com células não bloqueantes 'primeiro vence' compatíveis com no_std, incluindo OnceNonZeroUsize, OnceBool, OnceRef e OnceBox — `src/race.rs` · `OnceNonZeroUsize`
✓ Rotina de CI própria (xtask) que roda testes em estável/beta/MSRV, Miri e publica o crate com cargo publish — `xtask/src/main.rs` · `main`
✗ Licença dupla explícita via arquivos LICENSE-APACHE e LICENSE-MIT na raiz — `LICENSE-MIT` · `LICENSE-MIT`

### mayeedwin/angular-plugin — descartar

- Código: 30 arquivos, 3 KB; linguagens: sh 2 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (apenas .github/LICENSE no índice, sem trecho que a confirme))
- Serve ao zylos: nada
- Já no plano: não

✓ Valida mensagem de commit contra regex de convenção type(scope): description e sai com erro se não casar — `commit-message-hook.js` · `regex`
✓ Hook de commit-msg instalado escreve no .git/hooks um chamador do validador Node — `scripts/install-hooks.sh` · `HOOKS_DIR`
✓ Script pós-edição que extrai caminho de arquivo do JSON de entrada do hook e só age em .ts/.html/.scss/.css — `scripts/lint-angular.sh` · `FILE_PATH`
✓ Sobe do diretório do arquivo até a raiz com package.json antes de rodar ESLint/Prettier — `scripts/lint-angular.sh` · `PROJECT_ROOT`
✓ O lint roda npx eslint --fix e npx prettier --write silenciosamente, tolerando falha — `scripts/lint-angular.sh` · `npx eslint --fix`
✗ Restante do repositório (agents/, commands/, skills/) é só Markdown de instruções, sem código executável além dos shell scripts e do validador — `skills/angular-generate/SKILL.md` · `SKILL.md`

### maziarzamani/eloverblik-mcp — descartar

- Código: 23 arquivos, 359 KB; linguagens: ts 7 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP em TypeScript que usa StdioServerTransport e McpServer do SDK oficial para expor 5 ferramentas — `src/index.ts` · `StdioServerTransport`
✓ Registro genérico de ferramentas com tratamento de erro que retorna content com isError — `src/server.ts` · `registerTool`
✓ Cliente HTTP com cache de access token, deduplicação de requisição em voo (inFlight) e retry com backoff para 429/503 — `src/client/eloverblik.ts` · `getAccessToken`
✓ Tipagem de erros com códigos específicos como INVALID_REFRESH_TOKEN, RATE_LIMITED e UPSTREAM_UNAVAILABLE — `src/client/eloverblik.ts` · `EloverblikError`
✓ Ferramenta get_time_series que achata o envelope CIM verbose em pontos {start,end,quantity,quality} com resolução 15min/hora/dia/mês/ano — `src/tools/timeSeries.ts` · `flattenSeries`
✓ Ferramentas list_metering_points e get_metering_point_details com validação zod dos ids GSRN de 18 dígitos — `src/tools/meteringPoints.ts` · `listMeteringPoints`
✓ Leitura de registros do medidor com datas ISO-8601 onde 'to' é exclusivo — `src/tools/meterReadings.ts` · `getMeterReadings`
✓ Bundle server.js de 349 KB (código minificado do SDK, não código próprio) além dos 7 arquivos TS reais — `server.js` · `Ez`

### mcgo/claude-code-security-audit — descartar

- Código: 11 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de instalação que apenas cria symlink da skill em ~/.claude/skills, sem lógica de auditoria — `install.sh` · `SKILL_DIR`
✓ Repositório não contém código executável além do shell: a árvore só tem Markdown, HTML, PDF e LICENSE — `README.md` · `security-audit`
✓ Arquivo de skill/prompt em Markdown, não implementação — `SKILL.md` · `security-audit`
✓ Escopos de auditoria definidos apenas como texto do help (full, docker, api, auth, dependencies, config, network), sem código que os implemente — `install.sh` · `security-audit`
✓ Template de relatório em HTML, não lógica de análise — `report-template.html` · `security-audit`
✓ Documentos de epics e um PDF de auditoria: conteúdo documental, não ferramenta — `docs/security-audit/security-audit-security-review-2026-02-06-113004.pdf` · `security-audit`

### mergifyio/mergify-cli — descartar

- Código: 34 arquivos, 10 KB; linguagens: sh 1 arq.; licença detectada: LICENSE: Copyright © 2021-2026 Mergify. All rights reserved.  (modelo: Proprietária (LICENSE: Copyright © 2021-2026 Mergify, All rights reserved) — não copiável)
- Serve ao zylos: Praticamente nada: não há implementação do CLI nem mecanismo em Rust reaproveitável, apenas um instalador de binário e skills em texto. No máximo inspiração trivial no padrão de instalador curl\|sh com checksum verificado.
- Já no plano: não

✓ Instalador POSIX que baixa binário de GitHub Release, detecta alvo por uname e valida SHA256SUMS com awk/grep fail-closed — `install.sh` · `detect_target`
✓ Função de download com curl com retry (8 tentativas, --speed-limit contra conexão presa) — `install.sh` · `fetch`
✓ Verificação de checksum que rejeita entrada SHA256SUMS malformada antes de sha256sum -c — `install.sh` · `sha256_check`
✓ O instalador só imprime instruções de completions para bash/zsh/fish, não escreve nos diretórios do shell — `install.sh` · `print_completion_hint`
✓ Ponto de entrada único que encadeia resolução de versão, download, extração (zip/tar.gz) e install -m 0755 — `install.sh` · `main`
✗ Arquivos de skills são apenas documentação (SKILL.md e referências .md de CI/test engine), sem código executável — `skills/mergify-test-engine-setup/references/jenkins.md` · `nenhum código (arquivo só de documentação)`
