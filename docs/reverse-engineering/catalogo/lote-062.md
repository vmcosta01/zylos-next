# Catálogo — lote 062

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 1 · garimpar 3 · descartar 45 · indisponível 1 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [entireio/cli](https://github.com/entireio/cli) | analisar a fundo | CLI madura em Go (2364 arquivos, MIT) que integra agentes de código externos via hooks, transcripts e checkpoints, com revisão multiagente — mecanismos concretos que reforçam F27/F37, embora parcialmente cobertos pelo plano. |
| 2 | [drewalth/claude-xcindex](https://github.com/drewalth/claude-xcindex) | garimpar | MCP server real em Swift sobre o index store do Xcode (LSP/LMDB) com rastreamento de frescor por hooks — mecanismo concreto, mas específico de Swift/macOS e o plano já cobre LSP/MCP. |
| 3 | [dtolnay/inventory](https://github.com/dtolnay/inventory) | garimpar | Crate minúscula e madura de registro distribuído de plugins tipados (lista ligada estática + macros collect/submit) que pode virar dependência para registro de ferramentas, skills e MCP no zylos, sem cobrir nada do plano por si só. |
| 4 | [gabrieldenny-del/outlook-extension](https://github.com/gabrieldenny-del/outlook-extension) | garimpar | Código real e completo de servidor MCP (FastMCP) que expõe e-mail e calendário do Outlook via COM no Windows — integração concreta que o plano do zylos não cobre. |
| 5 | [davidkc0/roomie-kit-plugins](https://github.com/davidkc0/roomie-kit-plugins) | descartar | Repositório sem nenhum código: só arquivos de configuração JSON, Markdown e um .mcp.json apontando para um plugin externo; nada reaproveitável para o zylos. |
| 6 | [dcuenot/claude-skills-updater](https://github.com/dcuenot/claude-skills-updater) | descartar | Não há código real: apenas um plugin.json, um SKILL.md e README, sem nenhuma linha de código executável, logo nada mecanicamente reaproveitável. |
| 7 | [decko/claude-code-notify](https://github.com/decko/claude-code-notify) | descartar | Shell script pequeno de notificação de desktop para o Claude Code; mecanismo já coberto pelo plano e sem valor para um projeto Rust multiplataforma. |
| 8 | [decurity/semgrep-smart-contracts](https://github.com/decurity/semgrep-smart-contracts) | descartar | Biblioteca de regras Semgrep para contratos inteligentes (Solidity/Cairo/Solana), sem relação com agentes de IA, gateway, RAG, MCP ou qualquer componente do zylos; licença CC BY-NC-SA impede uso comercial. |
| 9 | [deepvalueinvesting/deep-value-tase-plugin](https://github.com/deepvalueinvesting/deep-value-tase-plugin) | descartar | Não há código real: só Markdown de skills/prompts para análise de ações da TASE, sem Rust, sem licença e sem mecanismo executável aproveitável. |
| 10 | [dequelabs/axe-core-npm](https://github.com/dequelabs/axe-core-npm) | descartar | Código real e maduro, mas é um ecossistema JavaScript/TypeScript de testes de acessibilidade web (axe-core via Playwright/Puppeteer/WebDriver/CLI), sem mecanismo reaproveitável em Rust para o zylos. |
| 11 | [dev-mahmoud-elshenawy/optikit](https://github.com/dev-mahmoud-elshenawy/optikit) | descartar | CLI TypeScript para automação de projetos Flutter (build, clean, bump de versão, pod/CocoaPods) sem licença e sem nada reaproveitável para o zylos |
| 12 | [dhruvtilva/sentry](https://github.com/dhruvtilva/sentry) | descartar | Servidor MCP em JavaScript (não Rust) que só embrulha 4 chamadas REST da API do Sentry, sem mecânica além de fetch/stdio; o plano já cobre MCP completo e SOAR com muito mais profundidade. |
| 13 | [digital-flowers/claude-code-inspect](https://github.com/digital-flowers/claude-code-inspect) | descartar | Extensão de navegador TypeScript para inspecionar páginas no Claude Code; sem Rust e sem mecanismo além do MCP bridge que o plano já cobre com mais profundidade. |
| 14 | [digital-process-tools/claude-5h-window-spread](https://github.com/digital-process-tools/claude-5h-window-spread) | descartar | Ferramentas Python para publicar plugins do Claude Code (changelog, statusline, árvore de release) e calcular pings de janelas de 5h — nada reaproveitável para o zylos em Rust. |
| 15 | [dinoquinten/cleancode-assistant](https://github.com/dinoquinten/cleancode-assistant) | descartar | Coleção de plugins de prompt (markdown/JSON) e scripts shell/Node de colagem de templates, sem motor nem mecanismo reaproveitável pelo núcleo Rust do zylos |
| 16 | [dirkenglund/vvuq4ai-plugin](https://github.com/dirkenglund/vvuq4ai-plugin) | descartar | Não há nenhum código real: apenas 6 arquivos de metadados (manifestos Claude plugin, .mcp.json, README e LICENSE), 0 bytes de código em qualquer linguagem. |
| 17 | [dkmaker/mcp-rest-api](https://github.com/dkmaker/mcp-rest-api) | descartar | Servidor MCP único em TypeScript que expõe uma ferramenta HTTP genérica; o zylos já cobre isso com ferramentas HTTP/OpenAPI e servidor MCP próprios. |
| 18 | [dlewis7444/public-repo-readiness](https://github.com/dlewis7444/public-repo-readiness) | descartar | Não há código real: 6 arquivos, zero bytes de código, apenas um plugin/skill em Markdown para auditoria de prontidão de repositórios públicos, sem mecanismo executável reaproveitável. |
| 19 | [dmd/claudecode-channels-bluebubbles](https://github.com/dmd/claudecode-channels-bluebubbles) | descartar | Ponte MCP em TypeScript de um único canal (iMessage via BlueBubbles) com polling e uma ferramenta de resposta; o plano do zylos já cobre canais e MCP de forma mais ampla. |
| 20 | [drolosoft/immich-photo-manager](https://github.com/drolosoft/immich-photo-manager) | descartar | Servidor MCP em Python para gerenciar fotos do Immich (álbuns, busca, PDF) — domínio alheio ao zylos e o plano já cobre MCP servidor/cliente nas fases 27A e 37.16 |
| 21 | [droppdeadz/thai-meme-sounds](https://github.com/droppdeadz/thai-meme-sounds) | descartar | Plugin de sons para Claude Code (bash + mp3), sem código Rust nem mecanismo aplicável ao zylos. |
| 22 | [dwmetz/malchela](https://github.com/dwmetz/malchela) | descartar | Toolkit Rust de análise de malware/forense macOS com MCP próprio, mas sem mecanismos de orquestração de agentes que o zylos ainda não cubra. |
| 23 | [easedup/plugin](https://github.com/easedup/plugin) | descartar | Não há código real: são só arquivos Markdown (prompts/skills de educação para Claude/MCP), sem nenhuma linha executável. |
| 24 | [eclipse-jdtls/eclipse.jdt.ls](https://github.com/eclipse-jdtls/eclipse.jdt.ls) | descartar | Servidor de linguagem Java (LSP) em Java/Eclipse, domínio e stack sem relação com o zylos em Rust; não há mecanismo reaproveitável que o plano não cubra. |
| 25 | [enderphan94/web_scan](https://github.com/enderphan94/web_scan) | descartar | Não há código real: 5 arquivos, 0 bytes de código, nenhum símbolo nos trechos (só manifestos de plugin Claude e um SKILL.md), e sem licença. |
| 26 | [enrichlayer/claude-plugins](https://github.com/enrichlayer/claude-plugins) | descartar | Não há código real: 0 bytes de código em 11 arquivos, tudo JSON de manifesto e Markdown de skills/prompts de um plugin de enriquecimento de dados comercial (Enrichlayer), sem mecanismo executável em Rust. |
| 27 | [erinyu/coding-wisdom](https://github.com/erinyu/coding-wisdom) | descartar | É só um 'skill' de documentação em Markdown com três scripts Python triviais de capturar/buscar notas; nada de código executável reaproveitável para o zylos. |
| 28 | [etoyama/insight-blueprint](https://github.com/etoyama/insight-blueprint) | descartar | Código real e testado (Python/FastMCP + React), mas é um servidor MCP de gestão de designs de análise de dados, domínio distinto do zylos e cujos mecanismos (MCP servidor, aprovação com token, classificador de risco) já estão cobertos pelo plano. |
| 29 | [eugeneware/jpeg-js](https://github.com/eugeneware/jpeg-js) | descartar | Codificador/decodificador JPEG em JavaScript puro, sem relação com agentes de IA, gateway, MCP ou qualquer componente do plano do zylos. |
| 30 | [evz/tacofancy-api](https://github.com/evz/tacofancy-api) | descartar | API Flask de receitas de tacos sincronizadas do GitHub; nada de agentes, ferramentas ou infraestrutura reaproveitável para o zylos. |
| 31 | [fadelabs/phantom](https://github.com/fadelabs/phantom) | descartar | Código real e bem feito, mas é um sistema Python de engenharia/masterização de áudio (análise de loudness, espectro, máscara) com servidor MCP — domínio e stack sem relação com o zylos. |
| 32 | [fengzhyuan/scan-modules-plugin](https://github.com/fengzhyuan/scan-modules-plugin) | descartar | Plugin do Claude Code com um único script bash de hook (1 KB) e arquivos markdown de skill/comando, sem mecanismo reaproveitável para o zylos. |
| 33 | [fergalbittles/claude-handover](https://github.com/fergalbittles/claude-handover) | descartar | Não há nenhum código real: 0 bytes de código em 11 arquivos, apenas JSON de manifesto, YAML/Markdown de exemplo e README de plugin Claude; nada executável ou reaproveitável. |
| 34 | [flaticols/gobreaker](https://github.com/flaticols/gobreaker) | descartar | Ferramenta Go pequena e específica (detector de quebra de API via apidiff); o conceito é coberto por CI/gates do plano e o código não é reaproveitável em Rust. |
| 35 | [florianbruniaux/cc-sessions](https://github.com/florianbruniaux/cc-sessions) | descartar | Repositório minúsculo (21 arquivos, ~3 KB de shell) que só mede/indexa sessões do Claude Code; sem código real de agente, e o binário `cc-sessions` em Python sequer aparece na árvore/trechos. |
| 36 | [foreverskyou/toolbench-x](https://github.com/foreverskyou/toolbench-x) | descartar | É um benchmark Python (ToolBench-like) para gerar tarefas/tools mock e avaliar agentes via API OpenAI; nada é Rust nem reaproveitável como componente do zylos. |
| 37 | [franmastromarino/claude-prompt-library](https://github.com/franmastromarino/claude-prompt-library) | descartar | Gerenciador pessoal de prompts em PowerShell/bash para o Claude Code, sem relação com Rust, agentes, gateway, sandbox ou qualquer mecanismo do zylos. |
| 38 | [franzvill/claude-code-tab-title](https://github.com/franzvill/claude-code-tab-title) | descartar | Pequeno script Python de cosmética de terminal (título da aba do VS Code via hooks do Claude Code), sem mecanismo reaproveitável para o núcleo Rust do zylos. |
| 39 | [friendly0fire/gw2radial](https://github.com/friendly0fire/gw2radial) | descartar | Addon C++ de menu radial em overlay D3D11 para Guild Wars 2; nada relacionado a agentes de IA, gateway de modelos ou qualquer mecanismo do zylos. |
| 40 | [fseitun/claude-account-guard](https://github.com/fseitun/claude-account-guard) | descartar | Plugin Python pequeno e específico para hooks do Claude Code que verifica qual conta está logada por pasta; mecanismo trivial e sem sobreposição útil com o plano do zylos. |
| 41 | [furbysoup/status-quote](https://github.com/furbysoup/status-quote) | descartar | Ferramenta cosmética em Bash/Python que só troca os verbos do spinner do Claude Code em settings.json; sem Rust, sem mecanismo relevante ao zylos. |
| 42 | [furic/extract-alpha](https://github.com/furic/extract-alpha) | descartar | Sem nenhum código real: 6 arquivos, 0 bytes de código, só plugin.json, README e dois SKILL.md (skills de prompt para Claude), nada reaproveitável para o zylos. |
| 43 | [gemini-cli-extensions/code-review](https://github.com/gemini-cli-extensions/code-review) | descartar | Sem nenhum código real: só arquivos de documentação/prompts (README, SKILL.md, comandos TOML declarativos), zero bytes de código, nada reaproveitável ao zylos. |
| 44 | [genymobile/scrcpy](https://github.com/genymobile/scrcpy) | descartar | Código real e maduro, mas é um espelhador de tela Android em C/Java (vídeo, áudio, entrada via ADB/USB), domínio sem relação com agentes de IA, gateways de modelo, sandbox, MCP/RAG do zylos. |
| 45 | [gerson-ribeiro/save-your-work](https://github.com/gerson-ribeiro/save-your-work) | descartar | Não há código real: apenas um shell script de instalação trivial (cp de dois markdown) e arquivos de skill/documentação, sem nenhum mecanismo implementado de checkpoint ou recuperação de sessão. |
| 46 | [getmaxun/maxun](https://github.com/getmaxun/maxun) | descartar | Plataforma web de RPA/scraping em TypeScript/React (gravação de robôs de navegador), fora do escopo dos agentes do zylos, com licença AGPL contaminante e nenhum mecanismo Rust reaproveitável. |
| 47 | [getsentry/cli](https://github.com/getsentry/cli) | descartar | CLI TypeScript real e bem feita, mas totalmente acoplada ao domínio Sentry e sob licença FSL 1.1 (não aberta); o plano do zylos já cobre o que ela faz, em Rust, nos itens de CLI e governança. |
| 48 | [githubsecuritylab/codeql-community-packs](https://github.com/githubsecuritylab/codeql-community-packs) | descartar | É um conjunto de packs e queries CodeQL com CI/publish robustos, mas nada disso é um componente executável reaproveitável pelo zylos (Rust, gateway, agentes); a categoria FERRAMENTAS_CLI velha já não se aplica. |
| 49 | [glincker/featuredrop](https://github.com/glincker/featuredrop) | descartar | SDK TypeScript de anúncios de produto (novidades, changelog, tours e feedback em apps web) — código real, mas sem nenhum mecanismo útil para agentes de IA em Rust. |
| 50 | [exhuman777/cost-estimate](https://github.com/exhuman777/cost-estimate) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### entireio/cli — analisar a fundo

- Código: 2364 arquivos, 177 KB; linguagens: go 890 arq., sh 17 arq., ts 4 arq., ps1 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os adaptadores por agente (descoberta, hooks de ciclo de vida, parsing/chunking de transcript JSONL, comando de retomada de sessão) servem de referência real para o F27.8–27.12 e o 37.3; o fluxo de revisão multiagente com juiz e perfis Informa 37.17 e 34.11. Os arquivos de teste por agente (testdata JSONL de sessões reais) também servem de fixtures para os testes herméticos do 34.2.
- Já no plano: F27.8–27.12 e 27.15–27.16 (agentes externos/ACP), 37.3 (ganchos do laço do agente), 37.17 (revisão de código), 34.11 (conselho multiprovedor); parsing de transcript e fixtures por agente não estão explicitamente cobertos

✓ Interface `Agent` com identidade, leitura/gravação de sessão, chunking e reassembly de transcript por agente (Claude Code, Codex, Cursor etc.) — `cmd/entire/cli/agent/agent.go` · `Agent`
✓ Interface opcional `HookSupport` que instala hooks de ciclo de vida por agente e traduz hooks nativos em eventos normalizados — `cmd/entire/cli/agent/agent.go` · `HookSupport`
✓ Analisador de transcript que extrai arquivos modificados a partir de um offset do JSONL do agente — `cmd/entire/cli/agent/agent.go` · `TranscriptAnalyzer`
✓ Comando `entire review` que roda N agentes revisores em paralelo sobre a branch/worktree e um juiz consolida o veredito, com perfis salvos — `cmd/entire/cli/review/cmd.go` · `NewCommand`
✓ Orquestrador de revisão com timeout de revisor via contexto com causa privada e execução multiagente — `cmd/entire/cli/review/run.go` · `withReviewerTimeout`
✓ Git remote helper `entire://` implementando o protocolo pkt-line do git (capabilities, list, push, stateless-connect) sobre HTTP com autenticação JWT — `internal/remotehelper/githelper/run.go` · `Run`
✓ Tratamento de sinais com re-raise do sinal real (SIGTERM=143) e tratamento de Ctrl-C duplo para o CLI — `cmd/entire/main.go` · `dieFromSignal`
✗ Descoberta e registro de agentes externos (claude-code, codex, copilotcli, antigravity, cursor, factoryaidroid) com probes de configuração e verificação de hooks instalados — `cmd/entire/cli/agent/claudecode/discovery.go` · `discovery.go`

### drewalth/claude-xcindex — garimpar

- Código: 86 arquivos, 28 KB; linguagens: swift 10 arq., sh 7 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão 'servidor MCP que embute um subprocesso de linguagem e mantém cache/estado entre chamadas' e o rastreio de frescor (marcar símbolos de arquivos editados como desatualizados) são transferíveis para o item 37.18 (inteligência de código via LSP) e 27.24 (servidores MCP do editor). O código em si é Swift/macOS/Xcode, então só o desenho serve, não o código.
- Já no plano: 37.18 (LSP), 27.24, 27.16 (cliente MCP); frescor de índice não está coberto explicitamente

✓ Servidor MCP em Swift com transporte stdio, manipuladores de SIGINT/SIGTERM e desligamento limpo dos processos sourcekit-lsp filhos — `service/Sources/xcindex/main.swift` · `XcindexServer.register`
✓ Processador de requisições que mantém subprocessos e encerra tudo no shutdown — `service/Sources/xcindex/main.swift` · `RequestProcessor`
✓ Hook pós-edição registra arquivos Swift/ObjC editados em arquivo de estado para marcar símbolos como possivelmente desatualizados — `hooks/post-edit.sh` · `STATE_FILE`
✓ Rastreio de frescor do índice do Xcode comparando mtime dos arquivos Swift com o DataStore do DerivedData — `service/Sources/xcindex/Freshness.swift` · `stateFilePath`
✓ Hook pré-grep injeta contexto JSON (PreToolUse additionalContext) recomendando ferramentas semânticas em buscas Swift — `hooks/pre-grep.sh` · `SWIFT_TARGETED`
✓ Benchmark comparando consultas semânticas do índice (findRefs, blastRadius) contra grep textual, medindo latência fria/quente e arquivos economizados — `scripts/benchmark.py` · `XciSession`
✓ Cliente LSP e servidor MCP como módulos separados com suíte de testes própria, incluindo servidor LSP falso para testes — `service/Tests/xcindexTests/LSPClientTests.swift` · `FakeLSPServer`

### dtolnay/inventory — garimpar

- Código: 23 arquivos, 18 KB; linguagens: rs 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE na árvore))
- Serve ao zylos: Poderia ser dependência para registro distribuído de ferramentas, skills e plugins MCP (cada crate registra no registry sem lista central), inclusive no executor WASM do F17/F30, pois já lida com construtores em wasm. É utilitário genérico, não mecanismo próprio de agente, então cabe como dependência avaliada no cargo deny (F19.3/F13.9), não como fase nova.
- Já no plano: não

✓ Implementa registro distribuído de plugins tipados via lista ligada de nós estáticos com inserção atômica por compare_exchange — `src/lib.rs` · `Registry`
✓ Expõe a trait que vincula um tipo ao seu Registry e permite iteração por inventory::iter — `src/lib.rs` · `Collect`
✓ Iterador de plugins registrados que percorre os Node e devolve &'static T — `src/lib.rs` · `Iter`
✓ Trata o caso WebAssembly: guarda de inicialização idempotente com AtomicBool para evitar lista circular quando __wasm_call_ctors roda mais de uma vez — `src/lib.rs` · `Node`
✓ Exemplo de uso como registro de flags de linha de comando registrado a partir de qualquer arquivo fonte — `examples/flags.rs` · `Flag`
✓ Teste de integração que coleta itens submetidos por múltiplos módulos/arquivos — `tests/test.rs` · `test`
✓ Crate no_std com suporte a alvos wasm*-unknown-unknown documentado no nível do crate — `src/lib.rs` · `iter`
✗ Testes de compilação negativa (compiletest) cobrindo erros como coleta de tipos não-Sized e submit não-const — `tests/compiletest.rs` · `compiletest`

### gabrieldenny-del/outlook-extension — garimpar

- Código: 19 arquivos, 34 KB; linguagens: py 3 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pode servir como integração/ferramenta de e-mail no Windows-first do zylos (plano F28): o wrapper COM do Outlook é reaproveitável como base de ferramentas 'email.*' ou skill. O padrão de servidor MCP FastMCP já é coberto pelo F27, mas a camada de operações Outlook (pastas, rascunhos, calendário, resolução SMTP de Exchange) é mecânica concreta nova. Comandos Markdown de skills em outlook/commands/ ilustram o padrão de skills que o F37.12 já cobre.
- Já no plano: Servidor MCP: 27.1–27.5; integrações abertas: 28B (28.7–28.9, mas sem Outlook específico); skills: 37.12

✓ Servidor MCP com ~25 ferramentas de e-mail, rascunhos, envio, categorias e calendário registradas via decorador — `outlook/src/outlook_mcp/server.py` · `list_emails`
✓ Wrapper COM sobre Outlook.Application usando win32com, com inicialização de apartment COM e namespace MAPI em singleton — `outlook/src/outlook_mcp/outlook.py` · `_app_ns`
✓ Resolução de caminhos de pasta como 'inbox/Processado' ou '[e-mail removido]/Inbox', incluindo atalhos nomeados por constante de pasta — `outlook/src/outlook_mcp/outlook.py` · `_resolve_folder`
✓ Resolução de endereços SMTP de remetentes Exchange (legacy DN) via GetExchangeUser, GetExchangeDistributionList e PropertyAccessor com PR_SMTP_ADDRESS — `outlook/src/outlook_mcp/outlook.py` · `_address_entry_smtp`
✓ Criação, edição e envio de rascunhos com suporte a reply/reply_all/forward herdando o corpo citado — `outlook/src/outlook_mcp/server.py` · `create_draft`
✓ Operações de calendário com expansão de eventos recorrentes e resposta a convites (aceitar/talvez/recusar) — `outlook/src/outlook_mcp/server.py` · `respond_to_invite`
✓ Filtros de listagem de e-mails com escape de aspas em restrições DASL/SQL do Outlook — `outlook/src/outlook_mcp/outlook.py` · `list_emails`
✗ Empacotamento como Claude Desktop Extension (.mcpb) com build script que stageia o servidor e converte o ícone — `scripts/build-dxt.sh` · `main`

### davidkc0/roomie-kit-plugins — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O plugin claude-roomie-kit é só um wrapper de configuração: plugin.json e um .mcp.json que apontam para um servidor MCP externo, sem implementação própria — `plugins/claude-roomie-kit/.mcp.json` · `mcpServers`
✓ Plugin equivalente para o Codex, também apenas manifesto e .mcp.json, sem código — `plugins/codex-roomie-kit/.codex-plugin/plugin.json` · `plugin`
✓ O conteúdo real é um SKILL.md (instruções em Markdown para o agente), não lógica executável — `plugins/claude-roomie-kit/skills/roomie-kit/SKILL.md` · `roomie-kit`
✓ Distribuição como plugin de marketplace do Claude (manifesto de plugin e de marketplace), formato de empacotamento, não de implementação — `.agents/plugins/marketplace.json` · `plugins`
✗ A árvore tem 14 arquivos e nenhuma linguagem de código (0 bytes de código); apenas JSON de manifesto, Markdown e .gitignore — `.claude-plugin/marketplace.json` · `marketplace`
✗ Documentação de instalação (README/SETUP) em vez de código — `plugins/claude-roomie-kit/SETUP.md` · `SETUP`

### dcuenot/claude-skills-updater — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório tem só 4 arquivos, todos documentação/configuração, sem bytes de código em nenhuma linguagem — `README.md` · `skills-updater`
✗ Conteúdo principal é uma definição de skill (Markdown) para o Claude, não uma ferramenta CLI — `skills/skills-updater/SKILL.md` · `SKILL.md`
✗ Manifesto de plugin do Claude Code, indicando que o alvo é o ecossistema de plugins do Claude, não agentes Rust autônomos — `.claude-plugin/plugin.json` · `plugin.json`
✗ Licença MIT presente — `LICENSE` · `LICENSE`

### decko/claude-code-notify — descartar

- Código: 8 arquivos, 5 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: sim: notificações e presença já cobertas por 31.6, 31.8, 35.10 e F19/F20; hooks de laço do agente por 37.3

✓ Hook de Stop do Claude Code que lê o payload JSON do stdin e sai cedo se `stop_hook_active` for verdadeiro — `hooks/stop-hook.sh` · `STOP_HOOK_ACTIVE`
✓ Debounce por arquivo em /tmp com janela de 5 segundos usando o PID do processo pai — `hooks/stop-hook.sh` · `DEBOUNCE_FILE`
✓ Detecção de foco via tmux consultando `pane_active`, `window_active` e `client_flags`, e no macOS via `osascript` verificando o app em primeiro plano — `hooks/stop-hook.sh` · `PANE_ACTIVE`
✓ Extrai a última mensagem do assistente do payload e trunca o corpo em 80 caracteres — `hooks/stop-hook.sh` · `LAST_MSG`
✓ Resolve o nome da sessão lendo o transcript com `tac` buscando `custom-title`, com fallback ao nome do diretório, incluindo caminhos de worktree — `hooks/stop-hook.sh` · `TRANSCRIPT_PATH`
✓ Envia notificação de desktop com `osascript` no macOS e `notify-send` no Linux, sem suporte a Windows — `hooks/stop-hook.sh` · `notify-send`
✓ Script de teste que dispara uma notificação de verificação em cada plataforma suportada — `scripts/test-notification.sh` · `notify-send`

### decurity/semgrep-smart-contracts — descartar

- Código: 137 arquivos, 9 KB; linguagens: rs 2 arq., py 1 arq.; licença detectada: LICENSE: Attribution-NonCommercial-ShareAlike 4.0 International  (modelo: CC BY-NC-SA 4.0 (não comercial))
- Serve ao zylos: nada
- Já no plano: não

✓ Regras Semgrep para detectar chamadas de programa (CPI) arbitrárias em programas Solana em Rust, com casos marcados como inseguros ('ruleid') e seguros ('ok') — `rust/solana-arbitrary-program-call.rs` · `arbitrary_cpi_insecure`
✓ Regra de teste para fechamento inseguro de contas em Solana, comparando versão unsafe e safe com zeroização e gravacao de CLOSED_ACCOUNT_DISCRIMINATOR — `rust/solana-insecure-account-closing.rs` · `close_unsafe`
✓ Script de CI que valida metadados das regras YAML (category, cwe, likelihood, impact, confidence, subcategory) contra um schema JSON — `.github/scripts/validate-metadata.py` · `RegistryMetadataValidator`
✓ Regras de segurança específicas para exploits conhecidos como reentrância readonly da Curve — `solidity/security/curve-readonly-reentrancy.yaml` · `rules`
✓ Regras para Cairo/Starknet, como autenticação por tx.origin — `cairo/tx-origin-authentication.yaml` · `rules`
✓ Regras de performance de contratos (incremento de variável de estado em loop, etc.), fora do escopo do zylos — `solidity/performance/inefficient-state-variable-increment.yaml` · `rules`
✗ Makefile e workflows de CI dedicados a lint e validação de regras, não a código de produto — `Makefile` · `lint-rules`

### deepvalueinvesting/deep-value-tase-plugin — descartar

- Código: 21 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Plugin empacotado para Claude com marketplace e plugin.json, não biblioteca ou CLI — `.claude-plugin/plugin.json` · `json`
✓ Configuração MCP declarativa sem implementação de servidor — `.mcp.json` · `mcp`
✗ Árvore de 21 arquivos sem nenhum arquivo de código-fonte (bytes de código: nenhuma) — `README.md` · `skills`
✗ Skills em Markdown são apenas instruções textuais de metodologia de investimento — `skills/deep-value-methodology/SKILL.md` · `SKILL`
✗ Workflow de GitHub Actions para bump de versão, não funcionalidade de produto — `.github/workflows/version-bump.yml` · `version-bump`
✗ Glossário financeiro em hebraico como referência textual — `skills/hebrew-quality/references/financial-glossary.md` · `glossary`
✗ Skill de análise TASE com referências de design de documento e CSS de fonte — `skills/tase-analysis/references/heebo-font.css` · `css`

### dequelabs/axe-core-npm — descartar

- Código: 205 arquivos, 52 KB; linguagens: ts 44 arq., js 13 arq., mjs 1 arq., sh 1 arq.; licença detectada: MPL-2.0 (modelo: MPL-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Builder que injeta axe-core na página, roda axe.runPartial em cada frame e finaliza com axe.finishRun em página em branco — `packages/playwright/src/index.ts` · `AxeBuilder`
✓ Travessia recursiva de iframes coletando contextos e resultados parciais do axe — `packages/playwright/src/index.ts` · `runPartialRecursive`
✓ CLI em Node com commander que testa URLs e salva/vaza resultados JSON, saindo com código 1 se houver violações — `packages/cli/src/bin/cli.ts` · `program`
✓ Instrumentação de React que intercepta createElement e roda auditoria de acessibilidade a cada render com debounce — `packages/react/index.ts` · `reactAxe`
✓ Integração WebDriverIO com modo legado, troca de frames BiDi e coleta de resultados parciais — `packages/webdriverio/src/index.ts` · `AxeBuilder`
✓ Integração Selenium WebDriver com injector de axe em todos os frames e finishRun em nova janela — `packages/webdriverjs/src/index.ts` · `AxeBuilder`
✓ Runner que agrega resultados parciais de frames filhos — `packages/playwright/src/AxePartialRunner.ts` · `AxePartialRunner`
✓ Reporter que converte resultados do axe para o formato EARL — `packages/reporter-earl/src/axeResultToEarl.ts` · `axeResultToEarl`

### dev-mahmoud-elshenawy/optikit — descartar

- Código: 66 arquivos, 25 KB; linguagens: ts 38 arq., rb 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em TypeScript com yargs, comandos agrupados em módulos e modo dry-run global — `src/cli.ts` · `allCommands`
✓ Servidor MCP mínimo via SDK oficial (@modelcontextprotocol/sdk) expondo ferramentas sobre stdio — `src/commands/mcp/server.ts` · `startMcpServer`
✓ Comandos são apenas invocações de processos externos (flutter/fvm/pod) com validações de diretório — `src/commands/clean/flutter.ts` · `cleanProject`
✓ Limpeza iOS com retry configurável para pod install/repo update — `src/commands/clean/ios.ts` · `cleanIosProject`
✓ Constantes de caminhos e comandos fixos de Flutter/FVM/CocoaPods — `src/constants.ts` · `FLUTTER_COMMANDS`
✓ Sistema de aliases curtos (ok apk, ok tf) só de apresentação — `src/commands/config/aliases.ts` · `showAliases`
✓ Backup simples de arquivos antes de limpar, com retenção de 5 — `src/utils/services/backup.ts` · `createBackupWithCleanup`
✗ Pacote distribuído como plugin do Claude Code (.claude-plugin), sem arquivo de licença — `.claude-plugin/plugin.json` · `MCP_CONFIG`

### dhruvtilva/sentry — descartar

- Código: 15 arquivos, 7 KB; linguagens: sh 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada além da ideia (já trivial) de integrar o Sentry como fonte de erros via ferramenta HTTP ou servidor MCP externo; o código em si é um wrapper REST de ~200 linhas que o plano supera com os itens 27.x, 28.7 e F21.
- Já no plano: 27.1–27.5 (servidor MCP completo), 37.16 (cliente MCP completo), 21.2 (webhook/gatilhos SOAR), 28.7 (http.requisitar)

✓ Servidor MCP em Node que expõe quatro ferramentas (listar, buscar, obter e resolver issues do Sentry) via SDK oficial e transporte stdio — `server.js` · `StdioServerTransport`
✓ Autenticação por token de ambiente e requisições HTTP diretas à API do Sentry com tratamento de erro por status — `server.js` · `sentryRequest`
✓ Formatação de stacktrace extraindo frames da entrada de exception/stacktrace do evento — `server.js` · `formatStacktrace`
✓ Ferramenta de resolução que faz PUT mudando o status da issue para resolved — `server.js` · `sentry_resolve_issue`
✗ Script de polling em shell que consulta a cada 60 s issues críticas e apenas imprime um alerta textual — `bin/poll-sentry.sh` · `poll-sentry.sh`

### digital-flowers/claude-code-inspect — descartar

- Código: 140 arquivos, 25 KB; linguagens: tsx 34 arq., ts 18 arq., js 1 arq., mjs 1 arq.; licença detectada: LICENSE: Elastic License 2.0  (modelo: Elastic License 2.0 (não permissiva))
- Serve ao zylos: nada
- Já no plano: F27 (27.1-27.6, servidor MCP completo), 27.24 (servidores MCP vindos do editor), 32.13 (terminais/agentes de terceiros); o canal browser→agente não agrega sobre isso

✓ Servidor bridge HTTP local (porta 9999) que recebe POST /message da extensão e injeta como notificação MCP 'claude/channel' na sessão — `apps/plugin/server.ts` · `mcp`
✓ Ferramenta MCP 'reply' que devolve a resposta ao navegador via SSE em /reply — `apps/plugin/server.ts` · `pushReply`
✓ Ferramenta MCP get_screenshot que recupera screenshot base64 armazenado por message_id — `apps/plugin/server.ts` · `parseDataUri`
✓ Painel de extensão de navegador com inspetor de elementos por aba, estado em sessionStorage e chat com o Claude — `apps/extension/src/panel/App.tsx` · `App`
✓ Hook de conversa com o canal do Claude usado pelo painel — `apps/extension/src/panel/hooks/useClaudeChannel.ts` · `useClaudeChannel`
✓ Content script que faz a ponte com a página inspecionada — `apps/extension/src/content/inspector.ts` · `inspector`
✓ Site demo de marketing em React/Vite (hero, about, story) sem relação com o produto — `apps/demo/src/app.tsx` · `App`
✗ Licença restritiva Elastic License 2.0, não permissiva — `LICENSE` · `LICENSE`

### digital-process-tools/claude-5h-window-spread — descartar

- Código: 61 arquivos, 406 KB; linguagens: py 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Calcula horários ótimos de 'pings' para janelas de uso de 5h do Claude Pro/Max por simulação exaustiva de combinações — `scripts/window-spread.py` · `find_optimal`
✓ Instala os pings como tarefas agendadas multiplataforma (launchd, cron, schtasks) — `scripts/window-spread.py` · `_validate_ping`
✓ Monta o CHANGELOG.md a partir de fragmentos em changelog.d/ com estados ok/finding/skip e códigos de saída 0/1/2 — `.oss/assemble_changelog.py` · `_NAME_RE`
✓ Renderiza uma linha de status para o Claude Code a partir de JSON no stdin, com cache e refresh destacado — `.oss/statusline.py` · `version_status`
✓ Monta uma árvore de release enxuta extraindo blobs por git ls-tree/cat-file e reescrevendo links de arquivos removidos — `.github/scripts/build_release_tree.py` · `cut_changelog`
✓ Valida a árvore de release contra a checklist do diretório de plugins (tamanhos, nomes Windows/macOS, credenciais, hooks) — `.github/scripts/check_release_tree.py` · `check_tree`
✗ Teste de fumaça do plugin: valida com o CLI claude e roda apenas o subcomando compute, nunca install/uninstall — `.github/scripts/smoke_release_tree.py` · `sniff`

### dinoquinten/cleancode-assistant — descartar

- Código: 137 arquivos, 30 KB; linguagens: py 7 arq., js 4 arq., sh 3 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: as habilidades em markdown são conteúdo de prompt, não código. No máximo, o padrão de skills (SKILL.md + referências) e o hook de detecção de modo plano ilustram ideias já cobertas pelo plano (37.2/37.12 e 37.4).
- Já no plano: 37.2, 37.4, 37.12 (skills e instruções de projeto); não há mecanismo novo

✓ CLI que só copia templates AGENTS.md e .sdd-principles.md para o diretório atual — `codex-sdd/bin/cli.js` · `initProject`
✓ Script que extrai seções de arquivos markdown e gera um template AGENTS.md embutido como string — `codex-sdd/scripts/sync-rules.js` · `buildAgentsTemplate`
✓ CLI de 15 regras de código limpo que copia e sincroniza arquivos de template — `codex/bin/cleancode-codex.js` · `updateProject`
✓ Hook de prompt que detecta sinais de modo plano por grep e emite um systemMessage — `cleancode/hooks/scripts/plan-mode-inject.sh` · `is_plan_mode`
✓ Hook de início de sessão que só verifica a existência de .cleancode-rules.md — `cleancode/hooks/scripts/session-start.sh` · `RULES_FILE`
✓ Script de preview que empacota componente React com esbuild em HTML autocontido — `ui-ux-design/scripts/render-preview.ts` · `assembleHtml`
✓ Banner de sessão que apenas imprime comandos do plugin no stderr — `system-and-database-design/hooks/banner.sh` · `banner`

### dirkenglund/vvuq4ai-plugin — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas arquivos de configuração/manifesto, sem nenhum arquivo .rs, .py, .ts ou outro código fonte — `.claude-plugin/plugin.json` · `plugin.json`
✗ O resumo declara explicitamente 'nenhum arquivo de código encontrado' nos trechos centrais — `README.md` · `README.md`
✗ O tamanho total do repositório é 0 KB de código, com linguagens listadas como 'nenhuma' — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Há um arquivo .mcp.json indicando configuração de servidor MCP, mas sem implementação que o acompanye — `.mcp.json` · `.mcp.json`
✗ Licença MIT presente, mas não há código licenciado para avaliar — `LICENSE` · `LICENSE`

### dkmaker/mcp-rest-api — descartar

- Código: 22 arquivos, 20 KB; linguagens: js 2 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 28.7, 28.8 e 27.1-27.6 (ferramenta HTTP, OpenAPI e servidor MCP completos)

✓ Servidor MCP em Node que roda por stdio e registra capacidades de tools e resources — `src/index.ts` · `StdioServerTransport`
✓ Uma única ferramenta test_request que faz requisições HTTP via axios contra REST_BASE_URL — `src/index.ts` · `RestTester`
✓ Sanitiza cabeçalhos sensíveis, mascarando authorization e api key como [REDACTED] — `src/index.ts` · `sanitizeHeaders`
✓ Valida que o endpoint é só caminho, rejeitando URLs completas, e valida host opcional com protocolo http/https — `src/index.ts` · `isValidEndpointArgs`
✓ Limita o tamanho da resposta a 10KB por padrão via REST_RESPONSE_SIZE_LIMIT — `src/index.ts` · `RESPONSE_SIZE_LIMIT`
✓ Autenticação Basic, Bearer ou API key injetada a partir de variáveis de ambiente — `src/index.ts` · `AUTH_BEARER`
✓ Exposição de recursos MCP que leem markdown de configuração e exemplos do disco — `src/index.ts` · `ReadResourceRequestSchema`
✓ Script de build que gera version.ts e copia recursos para o build — `scripts/build.js` · `main`

### dlewis7444/public-repo-readiness — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem nenhum arquivo de código: a árvore contém só plugin.json, documentação e uma skill em Markdown — `README.md` · `public-repo-readiness`
✓ Licença MIT presente, mas sem código para licenciar — `LICENSE` · `MIT`
✗ O 'produto' é uma skill do Claude empacotada como plugin, definida apenas por um manifesto JSON, não por implementação — `.claude-plugin/plugin.json` · `plugin`
✗ A única pasta funcional é uma skill em Markdown (instruções em texto, não código) — `skills/public-repo-readiness/SKILL.md` · `SKILL`
✗ Nenhuma linguagem de programação registrada (bytes de código: nenhuma) e tamanho total de 0 KB de código — `PRIVACY.md` · `privacidade`

### dmd/claudecode-channels-bluebubbles — descartar

- Código: 7 arquivos, 8 KB; linguagens: ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de essencial: o padrão de canal com polling e auto-recuperação de ID de conversa já é coberto pelos itens de canais (15.8, 35.10) e a integração MCP pelo F27; é TypeScript específico do iMessage, não reaproveitável em Rust.
- Já no plano: 15.8, 35.10, F27 (27A/27.2), F22 não; canais e MCP já cobertos

✓ Servidor MCP que registra uma ferramenta 'reply' para enviar mensagem à conversa iMessage via API REST do BlueBubbles — `server.ts` · `sendMessage`
✓ Polling de mensagens de entrada a cada 5 segundos com cursor de timestamp e deduplicação por GUID — `server.ts` · `pollOnce`
✓ Auto-recuperação do chat GUID obsoleto consultando /chat/query quando o polling retorna 404 — `server.ts` · `resolveChatGuid`
✓ Entrega de mensagens de entrada ao cliente via notificação MCP experimental 'notifications/claude/channel' — `server.ts` · `mcp.notification`
✓ Transporte stdio do SDK MCP oficial para conectar o servidor — `server.ts` · `StdioServerTransport`
✓ Podar o conjunto de GUIDs vistos quando excede 200 entradas para não crescer indefinidamente — `server.ts` · `seenGuids`
✓ Configuração por variáveis de ambiente (BLUEBUBBLE_PASS/HOST/PORT/CONVERSATION) carregada de .env próprio, com senha na query string da URL — `server.ts` · `bbFetch`

### drolosoft/immich-photo-manager — descartar

- Código: 207 arquivos, 38 KB; linguagens: py 58 arq., sh 2 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: apenas padrões já conhecidos — verificação de versão do SDK MCP na entrada, ToolError com mensagem acionável ao modelo, e o cross-check cliente TS contra servidor Python, que poderia inspirar testes de conformidade do 27.28. O domínio (fotos do Immich) não tem relação com o zylos.
- Já no plano: 27.1–27.6 e 27.28 (servidor MCP completo e testes de conformidade), 37.16 (cliente MCP completo)

✓ Servidor MCP com transporte stdio ou HTTP (Streamable HTTP) escolhido por flag/env, servido por uvicorn na porta 8626 — `src/immich_mcp_server/__main__.py` · `_run`
✓ MCPServer criado com lifespan que instancia o cliente Immich e tolera credenciais ausentes sem derrubar o servidor — `src/immich_mcp_server/app.py` · `app_lifespan`
✓ Proteção contra DNS rebinding com lista configurável de Hosts extras (MCP_ALLOWED_HOSTS) via TransportSecuritySettings — `src/immich_mcp_server/app.py` · `TransportSecuritySettings`
✓ App HTTP com rota /health de liveness que não exige credenciais nem handshake MCP — `src/immich_mcp_server/server.py` · `_health`
✓ Cliente REST do Immich composto por mixins por área de API sobre uma base com credenciais e _request autenticado — `src/immich_mcp_server/immich_client.py` · `ImmichClient`
✓ Geração de PDF A4 (capa, índice, lugares, mapa de tiles do OpenStreetMap) com fpdf2, módulo puro que recebe bytes — `src/immich_mcp_server/pdf_export.py` · `Document`
✓ Verificação de compatibilidade entre cliente MCP TypeScript v2 e o servidor Python em stdio e HTTP, nos modos legacy/auto/2026-07-28 — `scripts/crosscheck-ts-client/run.mjs` · `exercise`
✓ 23 módulos de ferramentas sob tools/ (assets, search, albums, upload, duplicates etc.) registrados no servidor e reexportados para testes — `src/immich_mcp_server/server.py` · `_TOOL_MODULES`

### droppdeadz/thai-meme-sounds — descartar

- Código: 65 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de essencial: a ideia de feedback sonoro por evento do agente é cosmética e o plano não tem fase para isso; no máximo inspiração trivial de hooks por evento, já coberta de forma mais séria pelo item 37.3.
- Já no plano: não

✓ Script bash toca um mp3/wav/ogg aleatório da categoria do evento (session-start, task-complete, error, permission) em background — `scripts/play-sound.sh` · `play-sound.sh`
✓ Evita repetir o mesmo som consecutivo guardando o último em arquivo em /tmp — `scripts/play-sound.sh` · `LAST_PLAYED_FILE`
✓ Escolhe o player disponível em cascata: afplay (macOS), paplay, pw-play e ffplay como fallback — `scripts/play-sound.sh` · `afplay`
✓ Lê volume, pacote ativo e eventos habilitados de um config.json via python3 embutido, sem depender de jq — `scripts/play-sound.sh` · `ACTIVE_PACK`
✓ Configuração declarativa com volume, pacote de sons e eventos ligados/desligados — `config.json` · `enabled_events`
✗ Integra como plugin do Claude Code por hooks, com ganchos para eventos como task-complete e permission — `hooks/hooks.json` · `hooks.json`
✗ Empacotado como plugin/skill de marketplace (.claude-plugin) com README e SKILL.md, não é biblioteca nem serviço — `skills/thai-memes/SKILL.md` · `SKILL.md`
✗ A maior parte do repositório é conteúdo de áudio (pacotes gssspotted, khom, master daeng, phiicchaa) e não código — `sounds/khom/task-complete/khom - ganster.mp3` · `khom - ganster.mp3`

### dwmetz/malchela — descartar

- Código: 303 arquivos, 178 KB; linguagens: rs 83 arq., sh 6 arq., py 5 arq., ps1 2 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada que o plano não cobra melhor: o MCP do malchela é um wrapper thin de subprocessos (padrão já previsto em F27A/27.2 e 34.8, skill gerada de --help); o yara-backend e a análise Mach-O/PE são ferramentas de segurança ofensiva/forense fora do escopo dos agentes do zylos.
- Já no plano: 27.2, 27.4, 34.8 (wrapper MCP de CLIs externas e skill via --help)

✓ Servidor MCP em Node expõe cada binário CLI do toolkit via execFileSync com timeout de 60s, tool por tool com inputSchema — `.claude-plugin/mcp/index.js` · `StdioServerTransport`
✓ Crate yara-backend com engine de scan YARA-X embutido, cache, auditoria e testes de concorrência/determinismo — `yara-backend/src/backend.rs` · `YaraBackend`
✓ Ferramenta de análise de PE: entropy, imphash, packing, assinatura e scan YARA em módulos separados — `fileanalyzer/src/main.rs` · `pe_parser`
✓ Verificação de assinatura de código macOS parseando superblob CodeDirectory, entitlements e checando revogação OCSP — `codesign_check/src/main.rs` · `parse_superblob`
✓ Threat intel multi-fonte (VT, MalwareBazaar, OTX, GreyNoise, urlscan etc.) com uma fonte por arquivo em tiquery/src/sources/ — `tiquery/src/main.rs` · `resolve_api_key`
✓ Config compartilhada com modo offline (MALCHELA_OFFLINE), resolução de chaves de API em arquivos e registro idempotente de saída em case.yaml com lock de arquivo — `common_config/src/lib.rs` · `is_offline_mode`
✓ Desempacotamento estático de UPX, PyInstaller, .NET, NSIS e pyc sem executar a amostra — `unpack/src/engine.rs` · `detect`

### easedup/plugin — descartar

- Código: 16 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem bytes de código em nenhuma linguagem; todos os 16 arquivos são documentação ou prompts — `README.md` · `plugin`
✓ Configuração de servidor MCP apenas como referência externa em JSON, sem implementação — `.mcp.json` · `mcpServers`
✓ Manifesto de plugin do Claude Code, sem lógica própria — `.claude-plugin/plugin.json` · `plugin`
✓ Comandos em Markdown que são apenas prompts para criar materiais de aula — `commands/create-lesson.md` · `create-lesson`
✓ Comando de busca de currículo descrito em texto, sem implementação — `commands/search-curriculum.md` · `search-curriculum`
✗ Skills em Markdown de alinhamento curricular, sem código — `skills/curriculum-alignment/SKILL.md` · `SKILL`

### eclipse-jdtls/eclipse.jdt.ls — descartar

- Código: 1862 arquivos, 2 KB; linguagens: java 987 arq., js 8 arq., py 1 arq., kt 1 arq.; licença detectada: LICENSE: Eclipse Public License - v 2.0  (modelo: Eclipse Public License - v 2.0)
- Serve ao zylos: nada
- Já no plano: 37.18 cobre inteligência de código via LSP no zylos; este repositório é um LSP específico de Java em Java e não agrega código

✓ Implementa um servidor LSP completo para Java com handlers de LSP — `org.eclipse.jdt.ls.core/src/org/eclipse/jdt/ls/core/internal/handlers/JDTLanguageServer.java` · `JDTLanguageServer`
✓ Tratamento de conclusão de código com provedores e ranking — `org.eclipse.jdt.ls.core/src/org/eclipse/jdt/ls/core/internal/handlers/CompletionHandler.java` · `CompletionHandler`
✓ Importação de projetos via interface de importadores extensíveis — `org.eclipse.jdt.ls.core/src/org/eclipse/jdt/ls/core/internal/IProjectImporter.java` · `IProjectImporter`
✓ Observador de processo pai para encerrar o servidor quando o cliente morre — `org.eclipse.jdt.ls.core/src/org/eclipse/jdt/ls/core/internal/ParentProcessWatcher.java` · `ParentProcessWatcher`
✓ Comandos delegados do LSP (workspace/executeCommand) para Java — `org.eclipse.jdt.ls.core/src/org/eclipse/jdt/ls/core/internal/JDTDelegateCommandHandler.java` · `JDTDelegateCommandHandler`
✓ Correções rápidas e refatorações via processadores de propostas — `org.eclipse.jdt.ls.core/src/org/eclipse/jdt/ls/core/internal/corrections/QuickFixProcessor.java` · `QuickFixProcessor`
✓ Suporte a descompilação de bytecode com FernFlower — `org.eclipse.jdt.ls.core/src/org/eclipse/jdt/ls/core/internal/decompiler/FernFlowerDecompiler.java` · `FernFlowerDecompiler`

### enderphan94/web_scan — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não


### enrichlayer/claude-plugins — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É um wrapper de marketing em torno da API paga do Enrichlayer via MCP externo, sem código reaproveitável; o zylos já cobre MCP servidor/cliente e skills nas fases 27A e 37.12.
- Já no plano: 27A (27.1–27.5), 32.9, 37.12

✗ Arquivo de manifesto do marketplace, só metadados de catálogo, sem lógica — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Manifesto do plugin Enrichlayer, apontando servidor MCP externo, sem código próprio — `plugins/enrichlayer/.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração MCP que apenas referencia o serviço externo do Enrichlayer — `plugins/enrichlayer/.mcp.json` · `.mcp.json`
✗ Skill em Markdown puro (prompt/instruções), sem implementação — `plugins/enrichlayer/skills/enrich-csv/SKILL.md` · `SKILL.md`
✗ Skill de busca de tomador de decisão, só texto instrucional — `plugins/enrichlayer/skills/find-decision-maker/SKILL.md` · `SKILL.md`
✗ Skill de busca de e-mail corporativo, sem função, struct ou comando implementado — `plugins/enrichlayer/skills/find-work-email/SKILL.md` · `SKILL.md`
✗ Skill de pesquisa de conta, novamente apenas documentação — `plugins/enrichlayer/skills/research-account/SKILL.md` · `SKILL.md`
✗ Resumo confirma 0 bytes de código em nenhuma linguagem; nenhum arquivo .rs, .py ou .ts na árvore — `README.md` · `README.md`

### erinyu/coding-wisdom — descartar

- Código: 13 arquivos, 20 KB; linguagens: py 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script CLI que captura 'wisdom' via prompts interativos e escreve arquivos Markdown com frontmatter YAML — `scripts/capture_wisdom.py` · `create_wisdom_file`
✓ Script que apenas cria estrutura de diretórios (wisdom/development, debug, trivial, nonconsensus) e um README — `scripts/init_wisdom.py` · `init_wisdom`
✓ Busca por texto completo, categoria e tags lendo arquivos .md locais — `scripts/search_wisdom.py` · `search_full_text`
✓ Parser de frontmatter simples que extrai tags, data e título dos arquivos — `scripts/search_wisdom.py` · `parse_wisdom_file`
✓ Coleção contém só 2 itens de exemplo em Markdown (debug e nonconsensus) — `wisdom/debug/2026-03-05-change-one-thing-at-a-time.md` · `change`
✗ Manifesto de plugin do Claude (JSON de configuração do skill) — `.claude-plugin/plugin.json` · `plugin`

### etoyama/insight-blueprint — descartar

- Código: 336 arquivos, 64 KB; linguagens: py 46 arq., tsx 32 arq., ts 9 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: o zylos já tem servidor MCP próprio (F27A), aprovação única (F15) e classificador de risco de comando (34.1). O único padrão talvez citável é o token de aprovação com hash do conteúdo aprovado, que dialoga com 35.4/35.1, mas em outra linguagem e domínio.
- Já no plano: F27A (servidor MCP completo), 27.2 (transporte stdio), F15 (aprovação única, regras e expiração), 34.1 (classificador de risco), 35.1/35.4 (recibos e assinatura com anti-replay)

✓ Servidor FastMCP com ferramentas de designs e catálogo de fontes de dados (create/update/get/search) expostas via MCP — `src/insight_blueprint/server.py` · `create_analysis_design`
✓ CLI com três modos de partida: full (MCP stdio + WebUI), server (MCP SSE + WebUI) e headless — `src/insight_blueprint/cli.py` · `_start_full_mode`
✓ Servidor HTTP FastAPI separado que expõe a mesma camada de serviços via REST com CORS restrito a localhost — `src/insight_blueprint/web.py` · `create_design`
✓ Registro central de serviços tipado que liga Design/Catalog/Review/Rules services antes de subir servidor — `src/insight_blueprint/_registry.py` · `get_design_service`
✓ CLI de premortem que lê designs do stdin, avalia risco por níveis (SKIP/HIGH/HARD_BLOCK) e emite token de aprovação com hash do design; modos manual/review/auto com códigos de saída 0/1/2 — `skills/premortem/cli.py` · `_issue_token`
✓ Frontend React com abas Designs e Catalog, testes E2E Playwright e seções de revisão com comentários inline — `frontend/src/pages/design-detail/DesignDetail.tsx` · `DesignDetail`
✗ Suporte a lote com gravação atômica de manifest e recuperação de falha — `skills/_shared/crash_recovery.py` · `crash_recovery`

### eugeneware/jpeg-js — descartar

- Código: 49 arquivos, 61 KB; linguagens: js 3 arq.; licença detectada: LICENSE: Copyright (c) 2014, Eugene Ware All rights reserved. (modelo: MIT (LICENSE: Copyright 2014, todos os direitos reservados; decoder com Apache 2.0 e encoder com licença BSD/Adobe))
- Serve ao zylos: nada
- Já no plano: não

✓ Decodificador JPEG completo em JavaScript com Huffman e IDCT, expondo JpegImage — `lib/decoder.js` · `JpegImage`
✓ Função interna que constrói tabelas Huffman a partir dos comprimentos e valores do código — `lib/decoder.js` · `buildHuffmanTable`
✓ Decodifica varreduras baseline e progressivas (DC/AC primeiro e sucessivo) — `lib/decoder.js` · `decodeScan`
✓ IDCT e dequantização por bloco, portado do poppler — `lib/decoder.js` · `quantizeAndInverse`
✓ Codificador JPEG com tabelas de quantização e Huffman padrão de luminância e crominância — `lib/encoder.js` · `JPEGEncoder`
✓ Núcleo de DCT e quantização do codificador em duas passadas (linhas e colunas) — `lib/encoder.js` · `fDCTQuant`
✓ Testes com dezenas de fixtures JPEG/RGBA cobrindo CMYK, progressivo e casos com marcadores ruins — `test/index.js` · `test`

### evz/tacofancy-api — descartar

- Código: 44 arquivos, 39 KB; linguagens: py 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ API REST Flask-RESTful com recursos genéricos por tipo de receita e endpoint de taco aleatório — `app/api.py` · `RandomTacoResource`
✓ Loader que baixa arquivos .md do repositório tacofancy via PyGithub e categoriza por diretório — `app/github_loader.py` · `TacoFancyLoader`
✓ Extração de dados de receita convertendo markdown em HTML e lendo o primeiro H1 — `app/github_loader.py` · `extract_recipe_data`
✓ Sincronização incremental de contribuidores parando no último SHA processado e comitando a cada 50 — `app/github_loader.py` · `load_contributors`
✓ Modelos SQLAlchemy com relacionamentos muitos-para-muitos entre contribuidores e camadas de taco — `app/models.py` · `FullTaco`
✓ Metadados de sincronização persistidos com último commit SHA e horário — `app/models.py` · `SyncMetadata`
✓ Comandos CLI do Flask para inicializar o banco e carregar dados do GitHub (full/incremental) — `app/__init__.py` · `load_all`
✓ Ferramenta utilitária de slug e buscas aleatórias por offset — `app/utils.py` · `slugify`

### fadelabs/phantom — descartar

- Código: 180 arquivos, 62 KB; linguagens: py 46 arq., sh 4 arq., ps1 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Nada diretamente: é Python, domínio de áudio, e o que seria reaproveitável (servidor MCP stdio, cache de resultados, registro de ferramentas geradas) o plano já cobre nas fases 27A, 30 e 34.21 com núcleo próprio em Rust. No máximo, inspiração de padrões (esquema de erro estruturado, snapshot de schema de ferramentas).
- Já no plano: 27A (27.1-27.6), 30 (30.1-30.5), 34.21

✓ Servidor MCP em stdio que expõe funções de análise de áudio como ferramentas via FastMCP — `src/phantom/server.py` · `FastMCP`
✓ Cache LRU thread-safe de resultados de análise chaveado por SHA-256 do conteúdo do áudio mais função e fingerprint de configuração — `src/phantom/_cache.py` · `AnalysisCache`
✓ Fábrica que gera ferramentas MCP a partir de um registro (unary/pair/reference) com teste de snapshot do esquema — `src/phantom/server.py` · `_make_unary_tool`
✓ Erros convertidos em ToolError com esquema JSON estruturado e redação de caminhos absolutos — `src/phantom/server.py` · `_to_tool_error`
✓ Registro canônico de variáveis de ambiente com metadados declarativos verificados por teste contra o doctor — `src/phantom/_config.py` · `EnvVar`
✓ Carregador de perfis de gênero com cache por mtime, aliases, merge profundo e proteções de path traversal e profundidade de JSON — `src/phantom/_profiles.py` · `ReferenceProfile`
✓ Validação em lote com teto agregado de bytes decodificados lendo apenas cabeçalhos de arquivo — `src/phantom/server.py` · `_validate_batch_inputs`
✓ CLI com subcomandos de análise, comparação, correção e diagnóstico de instalação — `src/phantom/cli/doctor.py` · `doctor`

### fengzhyuan/scan-modules-plugin — descartar

- Código: 7 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada — a ideia de índice de módulos com verificação de frescor por hash já é coberta de forma mais ampla pelos itens de skills e índice sob demanda (37.12, 34.21) e o código é um script bash de ~40 linhas acoplado ao Claude Code.
- Já no plano: 37.12, 34.21

✓ Hook de SessionStart que sai silenciosamente se não existir o cache de módulos em .claude/modules/INDEX.md — `scripts/check-freshness.sh` · `INDEX_FILE`
✓ Extrai hash e data de uma linha SCAN_META do índice em cache com grep/cut — `scripts/check-freshness.sh` · `META_LINE`
✓ Obtém o HEAD atual do git para comparar com o hash em cache — `scripts/check-freshness.sh` · `CURRENT_HASH`
✓ Marca o cache como fresh ou stale comparando CACHED_HASH com o HEAD atual — `scripts/check-freshness.sh` · `STATUS`
✓ Injeta na conversa um lembrete de sistema mandando ler .claude/modules/INDEX.md antes de grep/glob — `scripts/check-freshness.sh` · `CACHED_DATE`

### fergalbittles/claude-handover — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O resumo registra zero bytes de código em qualquer linguagem e tamanho total de 0 KB, confirmando que o repositório é só documentação e dados de exemplo — `README.md`
✗ A árvore não contém nenhum arquivo .rs, .py, .ts ou similar; os únicos arquivos são JSON de plugin, YAML/Markdown de handover e .gitignore/LICENSE — `plugins/claude-handover/skills/handover/SKILL.md`
✗ É um plugin empacotado para o marketplace do Claude Code, não uma ferramenta CLI autônoma — `.claude-plugin/marketplace.json`
✗ O handover é apenas um arquivo de estado em YAML com contexto e atualizações datadas, sem qualquer motor que gere ou leia esse estado — `plugins/claude-handover/handovers/example-project/handover.yaml`
✗ Os 'recursos' do handover são só um índice YAML de exemplo apontando para documentos, sem parser ou código de carregamento — `plugins/claude-handover/handovers/example-project/resources/index.yaml`

### flaticols/gobreaker — descartar

- Código: 1158 arquivos, 16 KB; linguagens: go 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Compara a API pública de pacotes Go entre dois refs git usando worktrees temporárias, sem alterar o diretório de trabalho — `internal/git/git.go` · `OpenRepo`
✓ Detecta a branch padrão consultando refs/remotes/origin/HEAD e caindo para main/master — `internal/git/git.go` · `DetectDefaultBranch`
✓ Usa golang.org/x/exp/apidiff para calcular mudanças compatíveis e incompatíveis de tipos entre versões dos pacotes — `internal/git/status.go` · `comparePackages`
✓ Carrega pacotes Go de um diretório com packages.Load e exclui caminhos /internal/ por padrão — `internal/git/status.go` · `getPackagesFromPath`
✓ Report agrega o diff e expõe IsCompatible/HasChanges mapeando para os três casos de semver (major/minor/patch) — `gobreaker.go` · `Report`
✓ CLI com modo filesystem (--path) e modo repo, saindo com código 1 quando há quebra de API — `cmd/gobreaker/main.go` · `programOptions`
✗ Gera relatório textual com seções de mudanças incompatíveis e compatíveis por pacote — `pkg/breaking/diff.go` · `Diff.WriteText`

### florianbruniaux/cc-sessions — descartar

- Código: 21 arquivos, 3 KB; linguagens: sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script que mede a velocidade do comando discover limpando um cache em ~/.claude e exigindo >=3 padrões como não-regressão — `scripts/runner-discover.sh` · `DISCOVER_CACHE`
✓ Script de reindexação fria que apaga o índice de sessões JSONL e exige >=10 entradas — `scripts/runner-reindex.sh` · `INDEX_PATH`
✓ Script de métrica de rendimento: conta sessões com campo context não vazio sobre total de JSONL em ~/.claude/projects — `scripts/runner-yield.sh` · `WITH_CONTEXT`
✓ Hook PreToolUse que bloqueia comandos Bash destrutivos (rm -rf, DROP TABLE, truncate) por grep — `.claude/hooks/pre-tool-security.sh` · `TOOL`
✓ Índice de sessões gravado em ~/.claude/sessions-index.jsonl via binário python3 cc-sessions reindex — `scripts/runner-reindex.sh` · `reindex`

### foreverskyou/toolbench-x — descartar

- Código: 26 arquivos, 126 KB; linguagens: py 21 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Agente model-driven que executa tarefas chamando LLM em loop com métricas de exact match e cobertura de ferramentas — `ab_main_model_driven.py` · `ModelDrivenToolAgent`
✓ Geração paralela de tarefas sintéticas (sequential/parallel/mixture) via prompts de template com checkpoint persistente — `gpt_gentask.py` · `CheckpointManager`
✓ Geração de código de ferramenta mock em Python a partir de tarefas, salvando arquivos .py — `gpt_gentool.py` · `save_mock_code`
✓ Geração de exceções/uncertainties com hints e catálogo de dicas por tarefa — `gpt_genexception.py` · `extract_exception_hints`
✓ Exportador de trajectories no formato OpenAI com limpeza de campos — `export_openai_trajectory_clean.py` · `clean_ab_payload`
✓ Cliente LLM fixo em endpoint de proxy OpenAI com chave de ambiente — `gpt.py` · `GPT54`
✗ Adaptador para o framework EvalScope com runtime local — `evalscope_adapter/local_runtime.py` · `local_runtime`

### franmastromarino/claude-prompt-library — descartar

- Código: 12 arquivos, 12 KB; linguagens: ps1 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é tooling de prompts para Claude Code em PowerShell/bash; skills e gestão de skills no zylos (37.12) já cobrem equivalente funcional em Rust.
- Já no plano: 37.12 (skills completas), 37.3 (ganchos do laço do agente)

✓ CLI de biblioteca de prompts com comandos save/list/load/search/delete/edit/refresh/sync/init implementados em PowerShell — `bin/prompt-lib.ps1` · `Cmd-Save`
✓ Salva prompts como arquivos Markdown com frontmatter (description, category, tags) e mantém índice em JSON — `bin/prompt-lib.ps1` · `Parse-Frontmatter`
✓ Sincroniza cada prompt salvo como arquivo de comando em ~/.claude/commands com prefixo 'prompt:' para autocomplete do Claude Code — `bin/prompt-lib.ps1` · `Sync-Command`
✓ Busca por metadados do índice e por conteúdo de arquivos .md no diretório de prompts — `bin/prompt-lib.ps1` · `Cmd-Search`
✓ Ganchos PostToolUse do Claude Code que detectam edição de arquivo de prompt e reexecutam 'refresh' para atualizar metadados — `hooks/refresh-prompt.ps1` · `ConvertFrom-Json`
✓ Versão do gancho em bash usando jq para extrair o caminho do arquivo e chamar o binário prompt-lib — `hooks/refresh-prompt.sh` · `FILE_PATH`
✗ Empacotado como plugin do Claude Code (marketplace.json/plugin.json) e script binário multiplataforma — `bin/prompt-lib`

### franzvill/claude-code-tab-title — descartar

- Código: 9 arquivos, 9 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Ganha o tópico da sessão a partir do primeiro prompt do usuário e o grava como título de aba — `plugins/tab-title/tab-state.py` · `first_line`
✓ Mantém estado por sessão (tópico, marcador working/idle, dedup do último título) em arquivo em /tmp — `plugins/tab-title/tab-state.py` · `state_path`
✓ Escreve sequência de escape OSC do título diretamente no pty do processo pai claude — `plugins/tab-title/tab-state.py` · `write_title`
✓ Localiza um tty gravável subindo pela árvore de processos no Linux via /proc/<pid>/stat — `plugins/tab-title/tab-state.py` · `find_terminal_device_linux`
✓ Descobre o sessionId lendo ~/.claude/sessions/<pid>.json quando roda em modo --topic sem stdin — `plugins/tab-title/tab-state.py` · `find_session_id_from_process`
✓ Função de entrada lê payload JSON do stdin do hook e decide o título final — `plugins/tab-title/tab-state.py` · `main`
✓ Configura hooks do plugin (UserPromptSubmit, Stop, SessionStart) para chamar o script — `plugins/tab-title/hooks/hooks.json` · `hooks`

### friendly0fire/gw2radial — descartar

- Código: 166 arquivos, 81 KB; linguagens: h 11 arq., cpp 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ DLL injetada como addon no jogo via API gw2al, inicializando D3D11 e ImGui — `src/Main.cpp` · `gw2addon_load`
✓ Núcleo gerencia rodas radiais (mounts, novelties, markers) e roda thread COM dedicada — `src/Core.cpp` · `InnerInternalInit`
✓ Sistema de rodas customizáveis carregadas de pastas/ZIPs com config.ini e ícones — `src/CustomWheel.cpp` · `CustomWheelsManager::BuildWheel`
✓ Renderização do menu radial com shaders HLSL próprios e detecção de hover por ângulo do mouse — `src/Wheel.cpp` · `UpdateHover`
✓ Lógica específica de jogo: montar/desmontar com delay e fila de teclas condicional — `src/MountWheel.cpp` · `BypassCheck`
✓ Estados do jogo lidos via MumbleLink (mapa, personagem, montado, WvW) — `src/Core.cpp` · `InnerFrequentUpdate`
✓ Integração de UI de configuração via ImGui dentro do jogo — `src/Wheel.cpp` · `DrawMenu`

### fseitun/claude-account-guard — descartar

- Código: 29 arquivos, 8 KB; linguagens: py 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Praticamente nada: é um guard de conta do Claude Code em Python via hooks do editor, o zylos já cobre verificação de identidade e bloqueio nos próprios laços (F14/F16/F15). No máximo a ideia de 'e-mail esperado por pasta' como política declarativa, já coberta por 32.8 e 37.4.
- Já no plano: não (parcialmente coberto por 32.8, 37.3, 37.4 e F16)

✓ Parseia a saída JSON de `claude auth status` num dataclass com estado known/unknown, tolerando código de saída não-zero quando deslogado — `lib/auth_status.py` · `parse_auth_status`
✓ Avalia política de conta: sem login vira warning, e-mail fora da lista permitida vira error — `lib/policy.py` · `evaluate_account_policy`
✓ Resolve a lista de e-mails permitidos por pasta com casamento de prefixo de caminho mais longo (config global ou expectedByFolder) — `lib/resolve_allowed_emails.py` · `longest_prefix_folder_key`
✓ Hook UserPromptSubmit que roda `claude auth status` via subprocess com timeout de 10s e nunca levanta exceção — `hooks/account_guard_hook.py` · `_read_auth_status`
✓ Modo de falha configurável warn/block: em block sai com código 2 no stderr, em warn imprime systemMessage e additionalContext — `hooks/account_guard_hook.py` · `main`
✓ Em estado unknown avisa mas nunca bloqueia, e erros do plugin também nunca bloqueiam o usuário (sys.exit(0)) — `hooks/account_guard_hook.py` · `_warn`
✓ Config lida de ~/.claude/account-guard.json; ausente ou ilegível significa plugin silencioso — `hooks/account_guard_hook.py` · `_read_account_guard_config`
✗ Tem testes unitários reais cobrindo os quatro módulos centrais — `tests/test_hook.py` · `test_hook`

### furbysoup/status-quote — descartar

- Código: 38 arquivos, 27 KB; linguagens: sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Escreve a chave spinnerVerbs no settings.json do Claude Code com backup prévio — `src/apply.sh` · `spinnerVerbs`
✓ Resolução de packs por chave, alias, grupo e tags antes de aplicar — `src/apply.sh` · `resolve_token`
✓ Valida schema dos packs JSON (campos obrigatórios, limites de 10–25 verbos, regex de caracteres) — `src/validate.sh` · `ALLOWED`
✓ Suite de testes que aplica packs num settings.json temporário e confere contagens de entradas — `src/test.sh` · `pass`
✓ Packs são apenas listas de frases/verbos temáticos de franquias — `packs/startrek.json` · `verbs`
✗ Skill de documentação para criar packs customizados — `skills/create/SKILL.md` · `SKILL`

### furic/extract-alpha — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório não contém nenhum arquivo de código: 0 bytes de código e nenhum arquivo de código encontrado no resumo — `README.md` · `(nenhum símbolo, arquivo sem trecho de código)`
✗ Estrutura é de plugin Claude com manifesto de plugin, não de projeto Rust ou CLI — `.claude-plugin/plugin.json` · `(sem símbolo, JSON de manifesto)`
✗ Conteúdo principal são duas skills em Markdown: extract e prompt — `skills/extract/SKILL.md` · `(sem símbolo, Markdown)`
✗ Segunda skill é apenas documentação de prompt — `skills/prompt/SKILL.md` · `(sem símbolo, Markdown)`
✗ Arquivos restantes são licença e política de privacidade, sem lógica executável — `LICENSE` · `(sem símbolo)`
✗ Nenhum mecanismo concreto que o índice do plano não cubra; não há implementação a analisar — `PRIVACY.md` · `(sem símbolo)`

### gemini-cli-extensions/code-review — descartar

- Código: 10 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório tem 10 arquivos e nenhuma linguagem de código (0 bytes de código) — `README.md` · `code-review`
✓ A extensão é composta por comandos declarativos TOML, sem lógica implementada — `commands/code-review.toml` · `code-review`
✓ Skill definida apenas como documento Markdown — `skills/code-review-commons/SKILL.md` · `code-review-commons`
✓ Licença Apache-2.0 presente, mas cobrindo apenas documentação e prompts — `LICENSE` · `LICENSE`
✗ Segundo comando TOML para revisão de PR — `commands/pr-code-review.toml` · `pr-code-review`
✗ Manifesto de extensão do Gemini CLI, arquivo de configuração — `gemini-extension.json` · `gemini-extension`
✗ Instruções do projeto em Markdown, sem código executável — `GEMINI.md` · `GEMINI`

### genymobile/scrcpy — descartar

- Código: 387 arquivos, 170 KB; linguagens: h 97 arq., java 91 arq., c 87 arq., sh 20 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente C que parseia dezenas de opções de CLI e monta a linha de comando do servidor Android via adb — `app/src/cli.c` · `scrcpy_parse_args`
✓ Lança o processo do servidor no dispositivo via `adb shell app_process` com parâmetros serializados (codec, fps, tunnel_forward etc.) — `app/src/server.c` · `execute_server`
✓ Servidor Java no Android coordena captura de vídeo/tela, câmera e new display, gravando via SurfaceEncoder — `server/src/main/java/com/genymobile/scrcpy/Server.java` · `SurfaceEncoder`
✓ Valida strings de parâmetro para impedir injeção de caracteres especiais de shell na chamada do adb — `app/src/server.c` · `validate_string`
✓ Captura de áudio Android com fontes output/mic/playback e codecs opus/aac/flac/raw — `app/src/server.c` · `sc_server_get_audio_source_name`
✓ Encapsula conexão do servidor com callbacks on_connected/on_disconnected e sockets de vídeo/áudio/controle — `app/src/server.h` · `sc_server_init`
✓ Ponto de entrada com suporte a UTF-8 no Windows (CommandLineToArgvW) e modo OTG USB — `app/src/main.c` · `main_scrcpy`
✓ Utilitário de alocação segura contra overflow (malloc com checagem de multiplicação) — `app/src/util/memory.c` · `sc_allocarray`

### gerson-ribeiro/save-your-work — descartar

- Código: 9 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.5 (checkpoints e voltar atrás), 37.12 (skills completas com carregamento progressivo) e 34.19 (protocolo de sessão longa) já cobrem melhor o que este repo descreve em texto

✓ Script de instalação copia dois arquivos de skill para ~/.claude/skills; não implementa checkpoint nenhum — `install.sh` · `SKILLS_DIR`
✓ O script apenas cria o diretório de skills e usa cp; não há lógica de salvamento de progresso — `install.sh` · `SCRIPT_DIR`
✓ Instalação é só 'cp' dos markdown de skill, confirmando que o valor do repo está em texto, não em código — `install.sh` · `cp`
✓ A mensagem final descreve skills '/saving-progress' e '/continue-progress' como instruções ao agente, não como ferramentas executáveis — `install.sh` · `mkdir -p`

### getmaxun/maxun — descartar

- Código: 283 arquivos, 24 KB; linguagens: ts 118 arq., tsx 79 arq., js 13 arq., sh 3 arq.; licença detectada: AGPL (modelo: AGPL-3.0)
- Serve ao zylos: Nada diretamente: é um produto autônomo de RPA em TypeScript, e o que tangencia o zylos (operações de leitura em sites sem API, item 34.6 do zylos-rastreador) é coberto com mecanismo próprio em Rust. A licença AGPL inviabiliza absorver código.
- Já no plano: 34.6 (operações de leitura aprendidas em sites sem API no zylos-rastreador) cobre a única parte tangencial; o restante, não

✓ Serviço de navegador Playwright com plugin stealth que expõe WebSocket com token de serviço e endpoint de saúde que só revela o endpoint de controle a chamadas autorizadas — `browser/server.ts` · `isAuthorized`
✓ Núcleo interpretador de workflows gravados (pares onde/o quê) que executa robôs de scraping — `maxun-core/src/index.ts` · `Interpreter`
✓ Modelo de execução com flags de origem (API, SDK, MCP, CLI) e controle de parcialidade/mudança dos dados extraídos — `server/src/models/Run.ts` · `Run`
✓ Extração assistida por LLM com pipeline de páginas, escopo, paginação e validação de seletores — `server/src/sdk/aiExtract/pipeline.ts` · `aiExtract`
✓ Conversão de páginas raspadas em Markdown — `server/src/markdownify/markdown.ts` · `markdown`
✓ Agendamento e execução de robôs com workers, recuperação de execuções órfãs/travadas e fila de execuções — `server/src/server.ts` · `recoverOrphanedRuns`
✓ Gerenciamento de pool de navegadores remotos por socket para a gravação ao vivo — `server/src/browser-management/classes/RemoteBrowser.ts` · `RemoteBrowser`
✗ Worker MCP que expõe os robôs via MCP — `server/src/mcp-worker.ts` · `mcp-worker`

### getsentry/cli — descartar

- Código: 1400 arquivos, 53 KB; linguagens: ts 503 arq., tsx 20 arq., mjs 5 arq., js 4 arq.; licença detectada: LICENSE.md: # Functional Source License, Version 1.1, Apache 2.0 Future License  (modelo: Functional Source License 1.1 com Apache 2.0 Future License — uso restrito a produtos concorrentes durante o período de FSL)
- Serve ao zylos: Nada diretamente: é uma CLI TypeScript presa à API do Sentry, e o zylos já tem CLI em Rust e plano próprio para os mecanismos equivalentes. Ideias como fast-path de autocomplete e redação de argv sensível já têm análogos (F13.8/35.7 e 37.11).
- Já no plano: 37.11, 37.1–37.3, 35.7, 34.2, 27.2

✓ Mapa de rotas do CLI com ~40 comandos (auth, issues, releases, traces, replays, API genérica) construído com @stricli/core, com aliases plurais e rotas ocultas para retrocompatibilidade — `packages/cli/src/app.ts` · `routes`
✓ Ponto de entrada de biblioteca que expõe createSentrySDK com métodos tipados gerados para cada comando do CLI, sem passar pelo parser de strings — `packages/cli/src/index.ts` · `createSentrySDK`
✓ Runner com fast-path de autocomplete que evita carregar dependências pesadas (~280ms) e middleware de recuperação de erros (auto-login, trial, help em comando desconhecido) — `packages/cli/src/cli.ts` · `runCli`
✓ Redação de valores de flags sensíveis (token, auth-token) do argv antes de enviar telemetria, cobrindo formas --flag=v e --flag v — `packages/cli/src/cli.ts` · `redactArgv`
✓ Pré-carga do contexto do projeto: descoberta da raiz do projeto com cache, shim de configuração .sentryclirc e fixação do escopo de confiança do token de ambiente — `packages/cli/src/cli.ts` · `preloadProjectContext`
✓ Comando dedicado a listar e ver transcrições de conversas de agentes do Sentry Explore, com esquemas Zod para os itens de conversa — `packages/cli/src/commands/agent-conversation/index.ts` · `conversationRoute`
✓ Tipos e esquemas de validação (Zod) para OAuth device-code, feedbacks, replays, dashboards e eventos do Sentry exportados como API pública — `packages/cli/src/types/index.ts` · `SentryConfigSchema`
✗ Skills do sentry-cli publicadas como plugin (marketplace.json, SKILL.md e referências por comando) para uso por agentes de código — `packages/cli/plugins/sentry-cli/skills/sentry-cli/SKILL.md` · `SKILL.md`

### githubsecuritylab/codeql-community-packs — descartar

- Código: 4686 arquivos, 33 KB; linguagens: java 66 arq., cs 15 arq., sh 10 arq., rs 8 arq., py 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de bootstrap do devcontainer instala extensões gh (gh-mrva, gh-codeql-scan) e clona o repositório oficial do CodeQL — `.devcontainer/bootstrap.sh` · `gh extensions install`
✓ Script que compara dependências codeql/* dos qlpack.yml com as versões que o CLI pinado embarca, gerando tabela markdown de drift — `.github/scripts/build-codeql-lib-versions-table.sh` · `qlpack_codeql_deps`
✓ Script de compilação seletiva de queries em PRs: caminho rápido só para .ql folha, compilação estrita/leniente conforme arquivos alterados — `.github/scripts/pr-compile.sh` · `run_strict_full_compile`
✓ Script que valida configs do CodeQL compilando um banco de dados de teste Python para cada configs/*.yml alterado — `.github/scripts/pr-configs.sh` · `compile_config`
✓ Script que monta tabela de resumo de publicação com badges dinâmicos do shields.io que contam downloads ao vivo — `.github/scripts/build-publish-summary.sh` · `regex_escape`
✓ Script que resolve suites de query e conta queries por linguagem para tabela de release — `.github/scripts/build-query-suite-table.sh` · `lang_label`
✗ Script que fixa (pin) cada dependência codeql/* na versão exata do CodeQL Bundle de um release do CLI, sobrescrevendo '*' — `.github/scripts/pin-codeql-library-versions.sh` · `upstream_version_and_line`
✗ Script que baixa artefatos publish-result-* de um run mantendo só o mais recente por nome para evitar sobrescrita por fragmento antigo — `.github/scripts/download-latest-publish-results.sh` · `download_badge`

### glincker/featuredrop — descartar

- Código: 412 arquivos, 45 KB; linguagens: ts 100 arq., tsx 27 arq., mjs 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em Node com subcomandos init/add/migrate/build/validate/stats/doctor para gerenciar manifest de features, com telemetria PostHog embutida — `src/cli.ts` · `parseArgs`
✓ Núcleo decide se uma feature aparece como 'nova' com regras de audiência (plan/role/region), versão do app, feature flags e janela de tempo — `src/core.ts` · `isNew`
✓ Adaptadores de armazenamento para localStorage, IndexedDB, Postgres, Redis, MySQL, Mongo, SQLite e Supabase — `src/adapters/index.ts` · `SQLiteAdapter`
✓ Editor administrativo em React para o manifest JSON com validação por schema e agendamento de publicação/expiração — `src/admin/index.tsx` · `ManifestEditor`
✓ Integração com Angular via signals genéricos para expor contagem e descarte de novidades — `src/angular/index.ts` · `createFeatureDropService`
✓ Helpers de servidor para Astro que serializam manifest e IDs descartados num script JSON inline — `src/astro/index.ts` · `getManifestScript`
✓ Adapter em memória com watermark e conjunto de IDs descartados para testes e SSR — `src/adapters/memory.ts` · `MemoryAdapter`

### exhuman777/cost-estimate — indisponível

repositório inexistente ou privado
