# Catálogo — lote 067

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 8 · descartar 42 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [rhysd/actionlint](https://github.com/rhysd/actionlint) | garimpar | Linter real e maduro de workflows do GitHub Actions (parser de Expressions, arquitetura de regras plugáveis); não é Rust e o domínio é específico de CI do GitHub, mas como CLI externa validaria os workflows que o próprio zylos cria no item 37.1 |
| 2 | [rophy/claude-peer-channel](https://github.com/rophy/claude-peer-channel) | garimpar | Código real e pequeno em TypeScript que implementa canal de mensagens entre sessões locais de agente via sockets Unix + JSON-RPC, com descoberta por lockfile e resposta correlacionada — mecanismo concreto que o plano cobre só parcialmente (34.3, 27.26), mas exigiria reescrever em Rust. |
| 3 | [rust-lang/rust-analyzer](https://github.com/rust-lang/rust-analyzer) | garimpar | Analisador de código Rust real e massivo (salsa + hir) que serve de referência/biblioteca para o item 37.18 (inteligência de código via LSP), sem mecanismo novo fora do plano. |
| 4 | [ryanjmichie-git/forgeproof-plugin](https://github.com/ryanjmichie-git/forgeproof-plugin) | garimpar | Código Python real e bem testado de recibos de provenância (cadeia SHA-256 + assinatura Ed25519 via ssh-keygen), útil como referência conceitual para os recibos e assinaturas do zylos, mas é CLI/plugin fora do ecossistema Rust e o plano já cobre o tema. |
| 5 | [samiralibabic/claudecode-rexd-target](https://github.com/samiralibabic/claudecode-rexd-target) | garimpar | Cliente MCP/JSON-RPC em TypeScript sobre SSH (exec, fs, PTY) com código real e mecanismo de alvo remoto que o plano não cobre explicitamente, embora dependa de um servidor externo (rexd) não incluído. |
| 6 | [seungboshim/skills](https://github.com/seungboshim/skills) | garimpar | Coleção de skills em Markdown para Claude Code com poucos scripts reais, mas o hook de handoff e o migrador de sessões em sqlite são mecanismos concretos e reaproveitáveis que o plano não cobre explicitamente. |
| 7 | [sharkdp/fd](https://github.com/sharkdp/fd) | garimpar | CLI madura e pequena de busca de arquivos em Rust que pode ser embutida como ferramenta de descoberta de arquivos dos agentes, mas não traz mecanismo novo para as fases do plano. |
| 8 | [sirayhancse/snap-browser](https://github.com/sirayhancse/snap-browser) | garimpar | Script Node.js real e único (Playwright headless) que fotografa elementos de página por descrição em linguagem natural; é JS, não Rust, e não faz parte do núcleo de agentes, mas a escada de localização por papel/acessibilidade e a detecção de URL do navegador ativo são técnicas pequenas e reaproveitáveis. |
| 9 | [revathikbose/business-card-generator](https://github.com/revathikbose/business-card-generator) | descartar | Gerador Python de cartão de visita em PDF (reportlab), domínio gráfico/gráfico sem relação com agentes de IA, Rust ou qualquer subsistema do zylos. |
| 10 | [revolut-engineering/revolut-x-api](https://github.com/revolut-engineering/revolut-x-api) | descartar | SDK/CLI/MCP em TypeScript para corretora Revolut X (trading de cripto), domínio e tecnologia fora do escopo Rust do zylos, sem mecanismo reaproveitável que o plano não cubra |
| 11 | [riasistemas/claude-channel-instagram](https://github.com/riasistemas/claude-channel-instagram) | descartar | Repositório sem nenhum código real: só documentação, metadados de plugin e dois SKILL.md em Markdown, sem implementação em qualquer linguagem. |
| 12 | [rilwan99/scaffold-slack-app](https://github.com/rilwan99/scaffold-slack-app) | descartar | Não há código algum: só um README, um plugin.json e um SKILL.md (tutorial de scaffold de app Slack), sem bytes de código em nenhuma linguagem. |
| 13 | [rjspence3/claude-site-audit](https://github.com/rjspence3/claude-site-audit) | descartar | Sem nenhum código real: 4 arquivos, todos Markdown/JSON de plugin Claude (comando slash e manifesto), zero bytes de código, sem licença. |
| 14 | [robertoduessmann/weather-api](https://github.com/robertoduessmann/weather-api) | descartar | API HTTP em Go que raspaa o wttr.in com goquery; nada de agentes, ferramentas, sandbox, MCP ou execução de código aplicável ao zylos. |
| 15 | [run-as-root/toggl-claude-plugin](https://github.com/run-as-root/toggl-claude-plugin) | descartar | Servidor MCP em JavaScript específico da API do Toggl Track, domínio de rastreamento de tempo sem mecanismo genérico reaproveitável e já coberto pelo plano de MCP do zylos. |
| 16 | [rust-cli/anstyle](https://github.com/rust-cli/anstyle) | descartar | Código real e de alta qualidade, mas é biblioteca de estilização de terminal ANSI, sem qualquer relação com agentes de IA, gateway, execução ou orquestração do zylos. |
| 17 | [rust-cli/env_logger](https://github.com/rust-cli/env_logger) | descartar | Biblioteca de logging bem conhecida, sem mecanismo novo que o plano do zylos não cubra já com tracing/rastro. |
| 18 | [rust-ndarray/ndarray](https://github.com/rust-ndarray/ndarray) | descartar | ndarray é uma biblioteca numérica de arrays n-dimensionais, sem qualquer relação com agentes de IA, gateways de modelo, MCP/SOAR ou qualquer área do plano do zylos. |
| 19 | [rust-onig/rust-onig](https://github.com/rust-onig/rust-onig) | descartar | Biblioteca de binding Rust para regex Oniguruma, sem relação com agentes de IA, gateway, MCP, sandbox ou qualquer área do zylos. |
| 20 | [rustcrypto/hashes](https://github.com/rustcrypto/hashes) | descartar | Coleção madura de crates de funções de hash RustCrypto; código real e de qualidade, mas é infraestrutura criptográfica genérica, não mecanismo de agente que o plano não cubra. |
| 21 | [rustls/hyper-rustls](https://github.com/rustls/hyper-rustls) | descartar | É um conector TLS/HTTPS maduro e focado para hyper/rustls; infraestrutura de rede genérica, não mecanismo de agente que o plano não cubra. |
| 22 | [rustls/tokio-rustls](https://github.com/rustls/tokio-rustls) | descartar | Biblioteca madura de TLS para Tokio, sem mecanismo novo para o plano; serve apenas como dependência externa do gateway, não como fonte de código a assimilar. |
| 23 | [rustwasm/wasm-bindgen](https://github.com/rustwasm/wasm-bindgen) | descartar | Infraestrutura madura de FFI Rust↔Wasm/JS (runtime, macro e CLI de pós-processamento), não um mecanismo reaproveitável para agentes; no zylos aparece apenas como dependência transitiva do Leptos/Trunk e dos executores WASM, não como código a garimpar. |
| 24 | [sadeem-cloud/claude_odoo_timesheet_plugin](https://github.com/sadeem-cloud/claude_odoo_timesheet_plugin) | descartar | Plugin Python específico do Claude Code para lançar timesheets no Odoo; sem mecanismo reutilizável para o núcleo Rust do zylos e domínio (ERP/timesheet) fora do escopo. |
| 25 | [sagarr-shellkode/strands-sdk](https://github.com/sagarr-shellkode/strands-sdk) | descartar | Repositório sem nenhum código real: apenas um README.md, zero bytes de código e sem licença. |
| 26 | [sankahq/sanka-plugin](https://github.com/sankahq/sanka-plugin) | descartar | Plugin JS/Markdown de marketplace para clientes de IA (Claude/Codex) com skills geradas para o SaaS Sanka; sem código Rust ou mecanismo reaproveitável pelo zylos |
| 27 | [saurav-shakya/cli-share](https://github.com/saurav-shakya/cli-share) | descartar | CLI JavaScript pequena para compartilhar sessão de terminal como Gist; VT100 parser é interessante mas sem valor direto ao zylos (Rust) e já coberto por conceitos adjacentes no plano. |
| 28 | [sbounmy/bitcoin-companies-skills](https://github.com/sbounmy/bitcoin-companies-skills) | descartar | Não há código real: 7 arquivos, zero bytes de código, só Markdown, JSON de metadados e docs de plano — sem nenhum símbolo executável. |
| 29 | [seahyc/lark-cowork-plugin](https://github.com/seahyc/lark-cowork-plugin) | descartar | Não há nenhum código real: só arquivos .md (skills e comandos em Markdown) e um plugin.json, sem licença e sem bytes de código. |
| 30 | [seanmonstar/reqwest](https://github.com/seanmonstar/reqwest) | descartar | Biblioteca HTTP cliente genérica e madura; o zylos já usa/precisa de um cliente HTTP, não de reimplementá-lo, e nada aqui cobre mecanismo que o plano não tenha. |
| 31 | [sent1nelx/claude-activity-tracker](https://github.com/sent1nelx/claude-activity-tracker) | descartar | Código Python/shell real e funcional, mas é um tracker de telemetria local do Claude Code; o plano do zylos já cobre rastro, métricas e observabilidade de forma mais profunda (14.4/14.5/14.6, 23.9, 26.7). |
| 32 | [sentioxyz/sentio-ai-kit](https://github.com/sentioxyz/sentio-ai-kit) | descartar | Sem nenhum arquivo de código real: é apenas um pacote de skills/documentação Markdown para plugins do Claude, sem licença, nada executável ou reaproveitável em Rust. |
| 33 | [serde-rs/serde](https://github.com/serde-rs/serde) | descartar | Serde é a biblioteca padrão de serialização do Rust, infraestrutura genérica que o zylos já usa via crates.io; não há mecanismo novo a garimpar nem relação com gateway, agentes, MCP ou cockpit. |
| 34 | [sergicoder/prism](https://github.com/sergicoder/prism) | descartar | Repositório sem nenhum código: só arquivos Markdown (comandos e skills de prompt do Claude Code) e workflows de CI; nada executável para o zylos. |
| 35 | [serpapi/serpapi-claude-plugin](https://github.com/serpapi/serpapi-claude-plugin) | descartar | Sem nenhum código real (0 bytes, 12 arquivos, só JSON/Markdown e um logo); é apenas um plugin de marketplace do Claude Code que empacota a API web da SerpApi como skill, nada reaproveitável ao plano. |
| 36 | [seungjaeyuu/claude-project-bootstrap](https://github.com/seungjaeyuu/claude-project-bootstrap) | descartar | Bootstrap de projetos Claude Code em Python/markdown (hooks, templates e checadores de UI/SEO/Firebase), sem mecanismo reaproveitável em Rust para o zylos |
| 37 | [sharooncs/claude-windows-screenshot-paste](https://github.com/sharooncs/claude-windows-screenshot-paste) | descartar | Script AutoHotkey de conveniência para colar capturas de tela no Windows, sem código Rust e sem mecanismo relevante ao zylos. |
| 38 | [shawncholeva/mentor](https://github.com/shawncholeva/mentor) | descartar | Plugin de hooks do Claude Code em PowerShell/Bash/Python para coaching do usuário, sem mecanismo em Rust ou reaproveitável para o zylos. |
| 39 | [shaxbozaka/hunaras-mcp](https://github.com/shaxbozaka/hunaras-mcp) | descartar | Servidor MCP thin-client em TypeScript para uma API de recrutamento específica (hunaras.com); não há mecanismo geral reaproveitável que o plano do zylos ainda não cubra. |
| 40 | [shdowofdeath/claude-code-music](https://github.com/shdowofdeath/claude-code-music) | descartar | Scripts bash de hobby (Spotify/status line/TTS) para o Claude Code, sem relação com agentes de IA em Rust nem mecanismo reaproveitável ao zylos. |
| 41 | [shidoyu/scout](https://github.com/shidoyu/scout) | descartar | Plugin Python/shell para Claude Code que empacota busca e fetch web via MCP/skills, sem Rust nem mecanismo novo para o zylos. |
| 42 | [shiftleftsecurity/claude-plugins](https://github.com/shiftleftsecurity/claude-plugins) | descartar | É um plugin de scanner comercial (SAST/SCA da Shift Left/Qwiet) para Claude Code, feito de JS empacotado/minificado (blobs de ~313 KB com semver embutido), sem licença, sem nada reaproveitável para o Rust do zylos. |
| 43 | [siliconbrokers/genesis-governance-claude](https://github.com/siliconbrokers/genesis-governance-claude) | descartar | Não é código de produto: é um skill de prompt (Markdown) para governança de sessões Claude, com apenas dois scripts TypeScript que validam texto estrutural desses Markdowns — nada executável reaproveitável ao zylos. |
| 44 | [simonediroma/claude-ghost-writer](https://github.com/simonediroma/claude-ghost-writer) | descartar | Não há nenhum código real: 79 arquivos são só Markdown de prompts/personas/skills para o Claude Code e um workflow de release, sem uma linha executável. |
| 45 | [simons-plugins/indigo-claude-plugin](https://github.com/simons-plugins/indigo-claude-plugin) | descartar | Pacote de skills/docs/plugins para o Indigo (automação residencial em Python/macOS); não há Rust nem mecanismo reaproveitável para o zylos, e o plano já cobre skills e documentação vendorizada. |
| 46 | [simplyprint/simplyprint-claude-plugin](https://github.com/simplyprint/simplyprint-claude-plugin) | descartar | Scripts bash/PowerShell específicos da API do SimplyPrint (impressoras 3D): código real, mas domínio e técnica sem relação com o zylos e nada que o plano não cubra. |
| 47 | [sindresorhus/is-docker](https://github.com/sindresorhus/is-docker) | descartar | Micro-biblioteca JS (3 KB) que só detecta se roda dentro de Docker via /.dockerenv, cgroup e mountinfo — nada aproveitável para o zylos, que já tem detecção própria de Docker no Rust. |
| 48 | [sindresorhus/is-wsl](https://github.com/sindresorhus/is-wsl) | descartar | Microbiblioteca JS de 762 bytes que só detecta se está rodando dentro de WSL; o zylos já planeja detecção própria de WSL2 em Rust no F17.6 |
| 49 | [sindresorhus/open](https://github.com/sindresorhus/open) | descartar | Biblioteca JS minúscula para abrir URLs/arquivos/apps do SO; código real e bem testado, mas mecanismo trivial que o zylos já cobre nativamente (deep links, spawn de processos). |
| 50 | [sinzed/taskpilot](https://github.com/sinzed/taskpilot) | descartar | Protótipo TypeScript frágil que automatiza a web do ChatGPT/Claude via Puppeteer + grades recursivas de captura de tela; nada reaproveitável para o zylos, que já tem navegador/visual e execução planejados de forma mais robusta. |

## Detalhe por repositório

### rhysd/actionlint — garimpar

- Código: 850 arquivos, 56 KB; linguagens: go 61 arq., js 26 arq., mjs 4 arq., sh 3 arq., ts 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Como CLI externa (padrão do 27.10), poderia validar os arquivos .github/workflows/*.yml que o zylos gera ao cuidar dos próprios PRs (37.1) e no investigador de CI vermelho (34.5), antes de abrir o PR. O padrão dos geradores a partir de documentação oficial (gerar tabelas tipadas a partir de docs vivas) é um mecanismo reutilizável para manter catálogos de ferramentas/integrações do zylos sincronizados. O código em si é Go, então nada entra direto na base Rust.
- Já no plano: parcialmente: 37.1 e 34.5 cobrem criar/investigar CI, mas nenhum item cobre validação estática de workflows gerados; 27.10 cobre delegação a CLIs externas

✓ CLI real que instancia Command e roda o linter sobre stdin/stdout — `cmd/actionlint/main.go` · `Command`
✓ Máquina de linter configurável via LinterOptions (shellcheck, pyflakes, cor) que aplica regras e retorna erros com linha/coluna — `playground/main.go` · `NewLinter`
✓ Compilado para WASM e exposto ao navegador via binding js.Global().Get('window'), permitindo lint no playground web — `playground/main.go` · `runActionlint`
✓ Gerador que raspa a tabela de disponibilidade de contextos da documentação do GitHub e emite código Go tipado — `scripts/generate-availability/main.go` · `WorkflowKeyAvailability`
✓ Gerador que baixa action.yml de ações populares, valida inputs/outputs descontinuados e gera registro PopularActions — `scripts/generate-popular-actions/main.go` · `PopularActions`
✓ Gerador que faz parse do HTML dos docs de eventos e gera tabela de tipos de webhook (AllWebhookTypes) — `scripts/generate-webhook-events/main.go` · `AllWebhookTypes`
✓ Verificador que roda o linter sobre exemplos embutidos na documentação e compara com a saída esperada, mantendo docs e código sincronizados — `scripts/check-checks/main.go` · `Updater`
✗ Motor de expressões próprio com lexer e parser semântico das expressões ${{ }} do GitHub Actions — `expr_parser.go` · `expr_parser`

### rophy/claude-peer-channel — garimpar

- Código: 39 arquivos, 27 KB; linguagens: ts 8 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de um barramento local de sessões (descoberta por lockfile, ping, entrega com resposta correlacionada) é um desenho enxuto para o item 34.3 (coordenação de agentes no mesmo repositório) e para o 32.10 (painel de agentes paralelos), reaproveitável como especificação de protocolo ao reescrever em Rust. A marcação de input de par como não confiável conversa com 32.1/14.7.
- Já no plano: parcialmente: 34.3, 32.10, 27.26; sem item específico de canal entre sessões locais

✓ MCP servidor com ferramentas list_sessions, whoami e send_message que entrega texto a outras sessões como notification do Claude Code — `src/channel/mcp.ts` · `buildMcpServer`
✓ Reivindicação de nome de sessão com lock (proper-lockfile), sufixo aleatório em conflito e remoção de socket obsoleto — `src/channel/peer.ts` · `claimName`
✓ Descoberta de pares listando arquivos .lock nos diretórios de sessões e sondando com ping JSON-RPC antes de listar — `src/channel/peer.ts` · `listPeers`
✓ Resposta correlacionada: socket fica aberto por await_reply segundos num mapa de pendências e a resposta via replyViaPending reaproveita a conexão — `src/channel/peer.ts` · `replyViaPending`
✓ Modo host-level multiusuário: nome vira usuario/sessao, locks em /run/peer-channel e permissão 0o666 no socket para atravessar usuários — `src/shared/paths.ts` · `hostSockPath`
✓ Protocolo versionado com validação Zod dos params de entrega (from, message, in_reply_to, await_reply) e códigos de erro JSON-RPC — `src/shared/protocol.ts` · `DeliverParams`
✓ Instruções marcando mensagem de par como entrada não confiável e peer_user como autodeclarado (SO_PEERCRED ainda retorna null) — `src/channel/mcp.ts` · `INSTRUCTIONS`

### rust-lang/rust-analyzer — garimpar

- Código: 2397 arquivos, 160 KB; linguagens: rs 1446 arq., ts 21 arq., js 1 arq., py 1 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença MIT OR Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE presentes na raiz))
- Serve ao zylos: Referência e possível dependência para o item 37.18: o crate `ide`/`hir` do rust-analyzer pode embutir inteligência de código (diagnósticos de tipo, definição, exaustividade de match) nas ferramentas de edição do zylos sem implementar do zero. Os módulos de macro-expansão e salsa também servem de modelo para o rastro/cache incremental de execuções (F14/F18).
- Já no plano: 37.18 (inteligência de código via LSP); tangencialmente 30.x e 37.17

✓ Banco de dados incremental baseado em salsa com trait central SourceDatabase e entradas de texto de arquivo com durabilidade configurável — `crates/base-db/src/lib.rs` · `SourceDatabase`
✓ Gerência de arquivos e raízes de fonte em mapas concorrentes (DashMap) com setters que atualizam o banco — `crates/base-db/src/lib.rs` · `set_file_text_with_durability`
✓ Parser/avaliador de opções de compilação condicional (cfg) com diffs e checagem de átomo — `crates/cfg/src/lib.rs` · `CfgOptions`
✓ Enumeração das edições da linguagem com conversão de string e comparadores por versão — `crates/edition/src/lib.rs` · `Edition`
✓ Expansão de macros com tipos de erro estruturados (macro desabilitada, proc-macro ausente, overflow de recursão) renderizados como diagnóstico — `crates/hir-expand/src/lib.rs` · `ExpandErrorKind`
✓ Sistema de tipos completo com inferência, coerção, MIR e avaliação de constantes em memória — `crates/hir-ty/src/lib.rs` · `MemoryMap`
✓ Diagnósticos de IDE dedicados, incluindo checagem de match exaustivo via análise de padrões — `crates/hir-ide/src/diagnostics/match_check.rs` · `pat_analysis`

### ryanjmichie-git/forgeproof-plugin — garimpar

- Código: 52 arquivos, 408 KB; linguagens: py 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias para os recibos de execução assinados (35.1) e a assinatura Ed25519 com anti-replay e checagem de canonicalidade (35.4): o design de cadeia append-only, JSON canônico e verificação endurecida contra maleabilidade é reaproveitável como referência ao implementar em Rust. O motor em si é Python/CLI de plugin do Claude Code e não seria portado diretamente.
- Já no plano: 35.1 (recibos de execução), 35.4 (assinatura Ed25519 de plugins/skills), 14.4/14.5 (livro de evidências)

✓ Motor de provenância que monta cadeia de blocos com hash SHA-256 e assina com Ed25519 via ssh-keygen, com subcomandos init/record/finalize/verify — `skills/run/scripts/forgeproof.py` · `sign_ed25519`
✓ Implementação pura em stdlib do Ed25519 (RFC 8032) que rejeita encodings não canônicos (s >= L, y >= p, x não quadrado) — `skills/run/scripts/forgeproof.py` · `_ed25519_decode_point`
✓ Serialização JSON determinística (chaves ordenadas) usada como base de hash e verificação de integridade — `skills/run/scripts/forgeproof.py` · `canonical_json`
✓ Guarda de maleabilidade da assinatura: exige armor SSHSIG canônico sem bytes extras antes/depois do END — `skills/run/scripts/forgeproof.py` · `signature_is_canonical`
✓ Detecção do tipo MIME dos bundles .rpack testada contra ferramentas reais (update-mime-database, gio, file) em vários layouts — `stress/check_detection.py` · `layouts`
✓ Suite de estresse que roda o motor real de ponta a ponta em projetos gerados, verificando tamper (finalize recusa artefato alterado/ausente) — `stress/run_stress.py` · `lifecycle`
✓ Validação do esquema JSON dos bundles com mutações negativas que precisam falhar em caminho/keyword exatos — `stress/validate_schema.py` · `Draft202012Validator`
✓ Bundle de interop construído com o motor real (init -> records -> approval -> finalize) para verificação externa via cosign — `stress/make_bundle.py` · `engine`

### samiralibabic/claudecode-rexd-target — garimpar

- Código: 48 arquivos, 31 KB; linguagens: ts 16 arq., mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O desenho do cliente de alvo remoto (registro de alvos, guardas de caminho por workspaceRoots, buffers limitados de exec/PTY, RPC sobre ssh stdio) é referência direta para o item 32.13 (terminais vivos/PTY) e para uma eventual feature de execução remota por SSH nas ferramentas do zylos. Os testes unitários acompanham os módulos, o que ajuda a portar a lógica para Rust. O servidor rexd em si não está no repositório, então só o lado cliente serve.
- Já no plano: Parcialmente: 32.13 (PTY persistente) e 27.x (MCP/agentes de código) cobrem partes adjacentes; execução remota via SSH com alvos registrados e guardas de raiz não está no índice

✓ Servidor MCP em stdio que registra ferramentas de target, fs, exec e PTY, e instrui o cliente a substituir as ferramentas locais pelas remotas — `src/server.ts` · `McpServer`
✓ Registro de alvos em JSON validado (transporte, workspaceRoots, sshOptions, port) lido de ~/.config/rexd/targets.json ou REXD_TARGETS_FILE — `src/config.ts` · `loadTargetsFile`
✓ Gerenciador de conexões por chave projeto::alias que abre sessão remota via RPC session.open com timeout, capacidades e workspace_roots — `src/connection-manager.ts` · `openForTarget`
✓ Buffers de stdout/stderr com teto de bytes, truncamento marcado e espera por exit com waiters resolvidos por notificações exec.stdout/exec.stderr/exec.exit — `src/exec-manager.ts` · `ExecManager`
✓ Política de raízes permitidas no alvo remoto: guarda de caminhos, globs e textos de patch fora dos workspaceRoots, com modos strict e allow_within_server_roots — `src/paths.ts` · `guardRemotePath`
✓ Cliente JSON-RPC linha a linha sobre stdin/stdout de um processo ssh spawned (rexd --stdio), com timeouts, tail de stderr e notificações despachadas — `src/rpc.ts` · `RexdRpcClient`
✓ Gerenciador de PTYs remotos com buffer circular limitado, leitura com drain e eventos pty.output/pty.exit — `src/pty-manager.ts` · `PtyManager`
✓ Execução remota de comando com detach, timeout, teto de bytes e fallback best-effort de exec.wait quando não chega exec.exit — `src/remote-command.ts` · `startRemoteCommand`

### seungboshim/skills — garimpar

- Código: 101 arquivos, 85 KB; linguagens: sh 8 arq., py 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O hook de handoff é o que mais vale: viraria gatilho de contexto no laço do agente (base para 37.6) com a lógica de due/stamp já testada. O migrador de sessões oferece receita concreta para as sessões portáteis do 37.21 e a auditoria de harness serve de referência para o 37.12 (skills com carregamento progressivo). O resto (MBTI, UI, landing) não serve.
- Já no plano: parcialmente: 37.6 (compactação de contexto), 37.12 (skills), 37.21 (sessões portáteis); handoff por limiar de contexto e auditoria de harness não estão cobertos

✓ Hook Stop que mede o uso de contexto pelo último usage do transcript e ordena escrever handoff.md quando passa de 80% do limite, reinjetando o documento no SessionStart após clear/compact — `skills/handoff/hooks/handoff.py` · `context_size`
✓ Determina o limite de contexto por modelo (marcadores de modelos 200k vs 1M) com override por variável de ambiente HANDOFF_CONTEXT_LIMIT — `skills/handoff/hooks/handoff.py` · `limit_for`
✓ Migra sessões do Claude/Codex/opencode para caminho novo do repo: copia pastas de projeto, reescreve threads.cwd e project_roots em sqlite, rollout jsonl e trust de config.toml, com backup prévio — `skills/session-move/session-move.py` · `move_codex`
✓ Teste de regressão sem LLM que monta HOME falso com os bancos dos três e valida move, backups idempotentes e não mexer em caminhos parecidos — `skills/session-move/test-session-move.sh` · `fail`
✓ Auditoria read-only do harness (~/.claude) que agrega skills, bundles, marketplaces e plugins e emite findings.json com regras como broken-symlink e dormant-bundle — `skills/harness-audit/scripts/scan.sh` · `skill_entry_names`
✓ Comparador de snapshots de findings que mostra itens novos, desaparecidos e variações de totals em texto ou JSON — `skills/harness-audit/scripts/diff.sh` · `TOTALS_DIFF`
✓ Extrai histórico de usuário de Claude/Codex/Hermes (jsonl e sqlite readonly) e calcula métricas de comportamento (sessões, hora, comprimento, ferramentas chamadas) — `skills/prompt-mbti/scripts/analyze.sh` · `extract_codex`

### sharkdp/fd — garimpar

- Código: 61 arquivos, 98 KB; linguagens: rs 23 arq., sh 3 arq.; licença detectada: sem arquivo de licença (modelo: Dupla: MIT e Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE na raiz))
- Serve ao zylos: Poderia ser dependência (via crate lib ou binário embutido) para a ferramenta de busca/listagem de arquivos do agente, com gitignore e filtros já resolvidos e performance comprovada; o motor de placeholders de FormatTemplate é reaproveitável para saídas de ferramentas. Não cobre nada estrutural do plano.
- Já no plano: não

✓ Parser de CLI completo com busca por regex/glob, smart case, respeito a .gitignore/.fdignore e filtros de profundidade, tamanho, tempo e dono — `src/cli.rs` · `Opts`
✓ Varredura paralela do filesystem com configuração de threads, one_file_system, prune e ignore_contain (cache dirs) — `src/config.rs` · `Config`
✓ Execução de comandos sobre os resultados, em modo one-by-one ou batch com limite de argumentos via argmax — `src/exec/mod.rs` · `CommandSet`
✓ Motor de templates de saída com placeholders {}, {/}, {//}, {/}, {.}, {/.} parseados com Aho-Corasick — `src/fmt/mod.rs` · `FormatTemplate`
✓ Tratamento de entradas de diretório incluindo symlinks quebrados com profundidade preservada e caminhos iniciados por '-' protegidos — `src/dir_entry.rs` · `DirEntry`
✓ Sanitização de mensagens de erro para evitar escapes/injeção no terminal — `src/error.rs` · `SanitizeErr`
✓ Códigos de saída semânticos, incluindo KilledBySigint que re-emite SIGINT corretamente no Unix — `src/exit_codes.rs` · `ExitCode`

### sirayhancse/snap-browser — garimpar

- Código: 9 arquivos, 21 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de 'fotografar um elemento da página por descrição em lingu natural' e a escada de localização por papéis ARIA podem alimentar a ferramenta de navegador do zylos (item 34.24, árvore de acessibilidade com refs) e o diagnóstico de navegador do desktop (32.14, cookies importados). A detecção de URL do navegador ativo (AppleScript/UI Automation) é um mecanismo concreto e pequeno para o app desktop. O resto (empacotamento como skill/plugin Claude, port scan de dev server) é tangencial.
- Já no plano: 34.24 (página como árvore de acessibilidade), 32.14 (navegador do desktop) cobrem a direção geral; a técnica de screenshot por descrição de elemento não está citada explicitamente

✓ Tira screenshot de elemento de página em navegador headless via playwright-core, nunca da tela do sistema, com saída JSON de sucesso/erro — `skills/snap/scripts/snap.js` · `chromium`
✓ Detecta a URL da aba ativa do navegador em primeiro plano: AppleScript no macOS para Chrome/Safari e UI Automation do Windows via PowerShell — `skills/snap/scripts/snap.js` · `getFrontmostBrowserUrl`
✓ Varre portas comuns de dev server (5173, 3000, 8080 etc.) com HTTP GET de timeout curto para achar a URL quando não há navegador ativo — `skills/snap/scripts/snap.js` · `detectDevServer`
✓ Descobre o executável do Chrome/Edge/Brave por plataforma (caminhos no macOS, LOCALAPPDATA/Program Files no Windows, which no Linux) — `skills/snap/scripts/snap.js` · `findSystemChrome`
✓ Traduz uma descrição em linguagem natural para papel ARIA + dica de nome usando um mapa de palavras-chave — `skills/snap/scripts/snap.js` · `parseDescription`
✓ Escada de localização do elemento com getByRole/getByLabel/getByText/getByPlaceholder e fallback entre estratégias — `skills/snap/scripts/snap.js` · `findElement`
✓ Expande a caixa do elemento caminhando no DOM até o wrapper semântico mais próximo (section/card/panel), distinguindo coordenadas de viewport e de página — `skills/snap/scripts/snap.js` · `getComponentBox`

### revathikbose/business-card-generator — descartar

- Código: 7 arquivos, 12 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Python CLI que gera PDF pronto para gráfica com bleed, crop marks e barras CMYK — `scripts/card_generator.py` · `generate_card`
✓ Desenha marcas de corte nos quatro cantos usando reportlab canvas — `scripts/card_generator.py` · `draw_crop_marks`
✓ Desenha barras de verificação de cores CMYK fora da área de corte — `scripts/card_generator.py` · `draw_color_bars`
✓ Ajusta tamanho de fonte para caber no texto dentro da largura máxima — `scripts/card_generator.py` · `_fit_font_size`
✓ Posiciona logo no canto superior direito da zona segura redimensionando por proporção — `scripts/card_generator.py` · `place_logo`
✓ Três estilos de cartão definidos como dicionários de cores e flags — `scripts/card_generator.py` · `STYLES`
✗ Empacotado como plugin/skill do Claude (commands e SKILL.md), sem código Rust — `skills/business-card/SKILL.md` · `SKILL.md`

### revolut-engineering/revolut-x-api — descartar

- Código: 329 arquivos, 21 KB; linguagens: ts 136 arq., sh 4 arq., js 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente HTTP da API Revolut X com autenticação Ed25519, assinatura de requisições e tipos tipados de ordens/trades/transactions — `api/src/index.ts` · `RevolutXClient`
✓ CLI de trading (revx) com comandos de ordens, mercado, monitores de preço e estratégia grid — `cli/src/index.ts` · `createProgram`
✓ Servidor MCP em stdio que expõe ferramentas somente leitura da corretora e roteia trading para outro caminho — `mcp/src/server.ts` · `createServer`
✓ Paginação com janelas dinâmicas e retry respeitando limites de taxa da API — `api/src/pagination/index.ts` · `paginateWithDynamicWindows`
✓ Módulo de configuração com permissões seguras de chave privada e gravação atômica de arquivo — `api/src/config/settings.ts` · `writeFileAtomic`
✓ Framework próprio de evals de agente com juiz LLM, embeddings e relatório HTML para testar as ferramentas MCP — `integration-tests/src/eval-framework/index.ts` · `run-eval`
✗ Motor de bot grid com backtest, plano de níveis e matemática de grid embutida no CLI — `cli/src/engine/grid-bot.ts` · `grid-bot`

### riasistemas/claude-channel-instagram — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Distribuído como plugin do Claude com manifesto, não como biblioteca ou CLI implementada — `.claude-plugin/plugin.json` · `plugin`
✓ Declara um servidor MCP via arquivo de configuração, mas sem código-fonte que o implemente — `.mcp.json` · `mcp`
✗ Árvore tem 14 arquivos, todos Markdown/JSON/metadados; bytes de código por linguagem: nenhuma — `README.md` · `n/a`
✗ Skill 'configure' que é apenas instrução textual — `skills/configure/SKILL.md` · `n/a`
✗ Skill 'inbox' que é apenas instrução textual — `skills/inbox/SKILL.md` · `n/a`
✗ Pacote legal extenso (Privacy/Terms em três idiomas) reforçando que o conteúdo é documental — `PRIVACY.pt.md` · `n/a`

### rilwan99/scaffold-slack-app — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore tem 5 arquivos e nenhum com extensão de código; trechos centrais vazios ('nenhum arquivo de código encontrado') — `README.md` · `scaffold-slack-app`
✗ Repositório é empacotado como plugin do Claude (skills de agente), não biblioteca ou serviço Rust — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill única de scaffold em Markdown, sem implementação executável — `skills/scaffold-slack-app/SKILL.md` · `SKILL.md`
✗ Licença MIT presente, mas apenas como texto legal — `LICENSE` · `LICENSE`

### rjspence3/claude-site-audit — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (auditoria de site não é coberta; mas não há código para aproveitar)

✗ A árvore contém apenas um manifesto de plugin e dois arquivos de comando em Markdown, sem nenhum arquivo de código-fonte — `.claude-plugin/plugin.json` · `plugin.json`
✗ O comando de auditoria de site existe só como prompt de slash command, não como implementação — `.claude/commands/site-audit.md` · `site-audit.md`
✗ Existe uma cópia duplicada do mesmo comando fora da pasta .claude — `commands/site-audit.md` · `site-audit.md`
✗ O único arquivo além dos comandos é um README sem código associado — `README.md` · `README.md`
✗ Linguagens por bytes de código: nenhuma, confirmando ausência total de código — `README.md` · `README.md`

### robertoduessmann/weather-api — descartar

- Código: 22 arquivos, 9 KB; linguagens: go 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É um wrapper Go do wttr.in com cache TTL simples; mecanismo nenhum (HTTP proxy, scraping por seletor, cache em memória) cobre lacuna do plano nem supera o que as fases F28B (ferramenta HTTP/OpenAPI) e 34.6 já preveem de forma mais geral.
- Já no plano: 28.7/28.8 (ferramenta HTTP e OpenAPI) e 34.6 (operações de leitura em sites sem API) cobrem genericamente esse tipo de integração

✓ Servidor HTTP com rotas GET /weather/{city} e /v2/weather/{city} usando gorilla/mux com CORS — `main.go` · `CurrentWeather`
✓ Cache em memória com TTL, limpeza por goroutine a cada 10 segundos e mutex por cliente — `cache/client.go` · `cacheClient`
✓ Gerenciador singleton de caches nomeados via sync.Once — `cache/manager.go` · `NewCacheManager`
✓ Raspa wttr.in com seletores CSS frágeis (nth-child) via goquery para extrair temperatura e vento — `controller/weather.go` · `HTTPWeatherFetcher`
✓ Cache de 2 minutos por cidade no handler antes de chamar o provedor externo — `controller/weather.go` · `CurrentWeather`
✓ Parser genérico que extrai texto numérico de uma seleção goquery — `parser/parse.go` · `Parse`
✓ Configuração lida de variável de ambiente (só PORT, padrão 3000) — `config/config.go` · `Config`

### run-as-root/toggl-claude-plugin — descartar

- Código: 12 arquivos, 14 KB; linguagens: js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada essencialmente: é um conector específico de um SaaS de timesheet, e o zylos já cobre integrações HTTP/OpenAPI (28B) e servidor MCP completo (27A); no máximo serviria como mais um servidor MCP de terceiro a ser consumido pelo cliente MCP (37.16), sem precisar deste código.
- Já no plano: 27.1-27.7 (servidor/cliente MCP), 28.7-28.8 (ferramenta HTTP/OpenAPI), 37.16 (cliente MCP completo)

✓ Implementa servidor MCP com transporte stdio expondo 12+ ferramentas da API do Toggl (timer, projetos, tarefas, relatórios) — `index.js` · `McpServer`
✓ Carrega token de credencial de variável de ambiente ou arquivo fixo em ~/.claude/toggl/credentials — `index.js` · `loadToken`
✓ Cliente HTTP genérico que lança erro com status e corpo da API do Toggl — `index.js` · `togglFetch`
✓ Registra ferramentas com anotações MCP de efeito (readOnlyHint, destructiveHint, idempotentHint) e wrapper de erro que retorna isError — `index.js` · `register`
✓ Cronômetro implementado criando time entry com duration negativa e parando via PATCH no endpoint stop — `index.js` · `handleStopTimer`
✓ Resumo agregado por projeto e tarefa usando a Reports API v3 do Toggl — `index.js` · `handleGetSummary`
✗ Empacotado como plugin do Claude Code com manifestos de marketplace e skill de instruções — `skills/toggl/SKILL.md` · `SKILL.md`

### rust-cli/anstyle — descartar

- Código: 226 arquivos, 48 KB; linguagens: rs 56 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: Sem arquivo de licença na raiz; os crates individuais trazem LICENSE-APACHE e LICENSE-MIT (Apache-2.0 OU MIT por crate))
- Serve ao zylos: nada
- Já no plano: não

✓ Stream que adapta saída padrão/erro às capacidades do terminal, emitindo ANSI quando suportado e removendo códigos ao redirecionar para arquivo — `crates/anstream/src/lib.rs` · `AutoStream`
✓ Conversão de estilos genéricos anstyle para os tipos do crossterm (cores, efeitos, underline) — `crates/anstyle-crossterm/src/lib.rs` · `to_crossterm`
✓ Parser da sintaxe de cores do Git (ex.: 'bold red blue', hex) para anstyle::Style — `crates/anstyle-git/src/lib.rs` · `parse`
✓ Parser de códigos SGR/LS_COLORS (4-bit, 256, RGB 24-bit, sublinhado 58/59) para Style — `crates/anstyle-ls/src/lib.rs` · `parse`
✓ Conversões com perda entre cores ANSI 4-bit, 256 cores e RGB usando paleta e distância de cor modificada de cmetric — `crates/anstyle-lossy/src/lib.rs` · `color_to_ansi`
✓ Adaptadores de estilo entre anstyle e outras bibliotecas (ansi_term, owo-colors etc.) — `crates/anstyle-owo-colors/src/lib.rs` · `to_owo_style`
✓ Hiperlinks OSC 8 em terminal, com utilitários de URL para arquivos e hostname — `crates/anstyle-hyperlink/src/lib.rs` · `Hyperlink`
✓ Detecção de capacidades de terminal por SO (módulo específico do Windows) — `crates/anstyle-query/src/windows.rs` · `windows`

### rust-cli/env_logger — descartar

- Código: 59 arquivos, 90 KB; linguagens: rs 14 arq., py 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (LICENSE-APACHE e LICENSE-MIT presentes))
- Serve ao zylos: nada
- Já no plano: não

✓ Logger configurável por variáveis de ambiente (RUST_LOG) com directivas por alvo e nível — `src/lib.rs` · `env_logger`
✓ Builder que compõe filtro, escritor e formatador — `src/logger.rs` · `Builder`
✓ Formatador de registros com estilo ANSI por nível e formato configurável — `src/fmt/mod.rs` · `Formatter`
✓ Crates separado com parser de filtros reutilizável (sintaxe RUST_LOG) — `crates/env_filter/src/lib.rs` · `Filter`
✓ Escrita para stdout/stderr/pipe com escolha de cor — `src/writer/mod.rs` · `WriteStyle`
✓ Timestamp RFC3339 com precisão configurável via jiff — `src/fmt/humantime.rs` · `Timestamp`
✓ Suporte a logging estruturado chave/valor do crate log — `src/fmt/kv.rs` · `default_kv_format`

### rust-ndarray/ndarray — descartar

- Código: 200 arquivos, 191 KB; linguagens: rs 110 arq., sh 5 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 OU MIT (LICENSE-APACHE e LICENSE-MIT presentes; o resumo 'sem arquivo de licença' está errado))
- Serve ao zylos: nada
- Já no plano: não

✓ Crate de arrays n-dimensionais genéricos com tipo central ArrayBase e suporte opcional a BLAS para multiplicação de matrizes — `src/lib.rs` · `ArrayBase`
✓ Iteração paralela baseada em rayon com métodos par_map_inplace e Zip::par_for_each sob a feature rayon — `src/parallel/mod.rs` · `par_map_inplace`
✓ Aplicação de função em lock-step sobre vários produtores de arrays com desempenho sensível ao layout de memória — `src/zip/mod.rs` · `Zip`
✓ Verificações de invariantes de strides, overflow de tamanho e aliasing antes de indexar slices de dados — `src/dimension/mod.rs` · `can_index_slice_with_strides`
✓ Representação de layout de memória como bitset com flags CORDER/FORDER e cálculo de tendência — `src/layout/mod.rs` · `Layout`
✓ Iteradores base sobre ponteiros NonNull com offset por strides e DoubleEndedIterator para arrays 1-D — `src/iterators/mod.rs` · `Baseiter`
✓ Álgebra linear com multiplicação matriz-matriz e matriz-vetor e produto de Kronecker — `src/linalg/mod.rs` · `general_mat_mul`

### rust-onig/rust-onig — descartar

- Código: 43 arquivos, 86 KB; linguagens: rs 16 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Expõe um tipo Regex que envolve o motor Oniguruma via FFI para busca, match e capturas — `onig/src/lib.rs` · `Regex`
✓ Oferece API de busca com opções de codificação e sintaxe configuráveis — `onig/src/lib.rs` · `with_options_and_encoding`
✓ Implementa iteração de matches, capturas e split sobre texto — `onig/src/find.rs` · `find_iter`
✓ Define flags de opções de regex, busca e sintaxe do Oniguruma — `onig/src/flags.rs` · `RegexOptions`
✓ Compila o C do Oniguruma via cc, com suporte a wasm32 e musl — `onig_sys/build.rs` · `compile`
✓ Camada sys com bindings FFI gerados ou manuais do Oniguruma — `onig_sys/src/lib.rs` · `ffi`
✓ Permite limites de pilha e retry em match para evitar ReDoS — `onig/src/match_param.rs` · `MatchParam`

### rustcrypto/hashes — descartar

- Código: 456 arquivos, 7 KB; linguagens: rs 135 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (por crate, via LICENSE-MIT/LICENSE-APACHE); sem arquivo de licença na raiz)
- Serve ao zylos: Nada diretamente como mecanismo de agente; no máximo viria a ser dependência pronta (sha2/blake2) se o zylos precisar de hashing para integridade, mas isso já é commodity de crates.io.
- Já no plano: não

✓ Implementa Ascon-Hash256 como hasher fixo sobre o crate digest, sem unsafe — `ascon-hash256/src/lib.rs` · `AsconHash256`
✓ Implementa BASH-256/384/512 com serialização de estado e OIDs — `bash-hash/src/lib.rs` · `BashHash256`
✓ BLAKE2 genérico sobre tamanho de saída, com variantes MAC e inicialização customizada — `blake2/src/lib.rs` · `Blake2bMac512`
✓ Hasher BelT com OID ASN.1 registrado via macro do digest — `belt-hash/src/lib.rs` · `BeltHash`
✓ SHA-1 com aceleração por hardware em múltiplas arquiteturas (x86 SHA, ARM, LoongArch) — `sha1/src/compress/x86_sha.rs` · `compress`
✓ SHA-1 resistente a colisões com checagem UBC e fixtures dos PDFs Shattered — `sha1-checked/src/ubc_check.rs` · `ubc_check`
✓ MD5 com backends de compressão alternativos (soft e ASM LoongArch64) — `md5/src/compress/loongarch64_asm.rs` · `compress`
✓ Testes com vetores conhecidos (KAT) e dados de serialização por crate — `blake2/tests/mac.rs` · `mac`

### rustls/hyper-rustls — descartar

- Código: 24 arquivos, 37 KB; linguagens: rs 5 arq.; licença detectada: MIT (modelo: MIT (com LICENSE-APACHE e LICENSE-ISC presentes, típico de código herdado do rustls))
- Serve ao zylos: Como dependência pronta (crate) para dar TLS ao gateway/clientes HTTP do zylos, se ele já não usar reqwest/hyper com TLS. Não há mecanismo de agente, sandbox, MCP ou governança a garimpar — é uso direto de biblioteca, não código a assimilar.
- Já no plano: não — mas o plano já pressupõe rede/TLS pronta (ex.: 28.7 http.requisitar em crates/zylos-ferramentas/src/http.rs); nada a acrescentar

✓ Fornece um conector HTTPS para clientes hyper, implementando Service<Uri> que faz handshake TLS via tokio_rustls — `src/connector.rs` · `HttpsConnector`
✓ Builder em máquina de estados que obriga escolha explícita de raízes de confiança, esquema e versão HTTP — `src/connector/builder.rs` · `ConnectorBuilder`
✓ Extensão de configuração rustls que carrega certificados nativos da plataforma ou raízes webpki — `src/config.rs` · `ConfigBuilderExt`
✓ Enum de stream que unifica conexão HTTP pura e stream TLS com detecção de h2 via ALPN — `src/stream.rs` · `MaybeHttpsStream`
✓ Trait para resolver o nome do servidor TLS a partir da URI, com implementação padrão que remove colchetes de IPv6 — `src/connector.rs` · `ResolveServerName`
✓ Modo https_only que rejeita esquemas não HTTPS com erro explícito — `src/connector.rs` · `enforce_https`
✓ Exporta resolutores de nome de servidor fixos e padrão como API pública — `src/lib.rs` · `FixedServerNameResolver`

### rustls/tokio-rustls — descartar

- Código: 27 arquivos, 72 KB; linguagens: rs 6 arq.; licença detectada: sem arquivo de licença (modelo: Dual Apache-2.0/MIT (arquivos LICENSE-APACHE e LICENSE-MIT presentes na árvore))
- Serve ao zylos: Nada diretamente como código a copiar; no máximo seria uma dependência do crates.io para TLS no gateway (ex.: item 18.5 de servir o cockpit). Não há mecanismo específico de agentes que o plano não cubra.
- Já no plano: não

✓ Define um tipo unificado de stream TLS que abstrai client e server e implementa AsyncRead/AsyncWrite/AsyncBufRead — `src/lib.rs` · `TlsStream`
✓ Aceita conexões TLS assíncronas a partir de um ServerConfig do rustls — `src/server.rs` · `TlsAcceptor`
✓ Permite ler o ClientHello antes de escolher a configuração do servidor (SNI) e recuperar o socket em plaintext em caso de erro — `src/server.rs` · `LazyConfigAcceptor`
✓ Conecta a um domínio por TLS com suporte a 0-RTT (early data) e ALPN por chamada — `src/client.rs` · `TlsConnector`
✓ Motor comum queadapta sync read/write do rustls a AsyncRead/AsyncWrite e controla estados de handshake e shutdown — `src/common/mod.rs` · `Stream`
✓ Máquina de estados MidHandshake que retoma handshake interrompido, envia alerta TLS ou devolve o IO em erro — `src/common/handshake.rs` · `MidHandshake`
✓ Testes unitários cobrindo handshake, EOF, buffer limitado e regressões de issue — `src/common/test_stream.rs` · `stream_handshake`

### rustwasm/wasm-bindgen — descartar

- Código: 4346 arquivos, 858 KB; linguagens: rs 2046 arq., ts 18 arq., js 7 arq., sh 5 arq., cjs 1 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (arquivos LICENSE-APACHE e LICENSE-MIT na raiz e nos crates))
- Serve ao zylos: Nada diretamente: é dependência de terceiros que o cockpit Leptos e os executores WASM do F17 já puxam via crates.io, não código para assimilar. O mecanismo de CLI de pós-processamento de .wasm e de runner de testes em múltiplos alvos é interessante, mas coberto de forma mais simples pelos itens 17.3-17.8.
- Já no plano: não

✓ Runtime com tipo JsValue que representa objeto JS por índice em tabela do lado JS, com constantes NULL/UNDEFINED/TRUE/FALSE e construtores from_str/from_f64/from_bool — `src/lib.rs` · `JsValue`
✓ Conversão genérica entre tipos arbitrários via cast no JS, executando função monomorfizada até o import de descrição que a CLI reescreve em adaptador de identidade — `src/rt/mod.rs` · `wbg_cast`
✓ CLI de pós-processamento de módulo Wasm (via walrus) com modos de saída Bundler/Web/NoModules/Node/Deno/Module/Emscripten, geração de glue JS e tipos TypeScript — `crates/cli-support/src/lib.rs` · `Bindgen`
✓ Macro de atributo que parseia o item com syn e gera os bindings, com correção de cfg_attr, injeção de campo Parent para extends e detecção de retry quando o derive não resolve — `crates/macro-support/src/lib.rs` · `expand`
✓ Ponte Rust Future ↔ Promise hoje como shim fino sobre js-sys, reexportando future_to_promise, spawn_local e JsFuture, com suporte experimental a tokio só em emscripten — `crates/futures/src/lib.rs` · `future_to_promise`
✓ Motor de descrição de ABI com traits IntoWasmAbi/FromWasmAbi e helpers Nullable para compartilhar ABI entre Option e Nullable — `src/convert/mod.rs` · `NullableIntoWasmAbi`
✗ Runner de testes wasm em múltiplos alvos (node, deno, headless, emscripten, shell) dentro do crate CLI — `crates/cli/src/wasm_bindgen_test_runner/node.rs` · `node.rs contém o runner para Node.js do wasm-bindgen-test`

### sadeem-cloud/claude_odoo_timesheet_plugin — descartar

- Código: 16 arquivos, 24 KB; linguagens: py 7 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (apasta LICENSES existe, mas nenhuma licença SPDX identificada no resumo))
- Serve ao zylos: nada
- Já no plano: não

✓ Registra hooks UserPromptSubmit e Stop no settings.json do Claude Code de forma idempotente — `scripts/install_hooks.py` · `hook_already_registered`
✓ Cliente Odoo via XML-RPC com autenticação por senha ou API key, compatível com Odoo 14-18 — `scripts/odoo_connector.py` · `OdooConnector`
✓ Cria lançamentos de timesheet (account.analytic.line) com duração, tokens usados e id de sessão — `scripts/odoo_connector.py` · `create_timesheet`
✓ Hook Stop mede duração da sessão, extrai tokens e a última mensagem do usuário, e prepara correspondência de tarefa — `scripts/session_stop.py` · `_keyword_match_and_log`
✓ Correspondência offline de tarefas por difflib com fallback de criação automática de tarefa — `scripts/session_stop.py` · `difflib.get_close_matches`
✓ Estado de sessão e pendência persistido em arquivos JSON no diretório global de plugins — `scripts/utils.py` · `write_pending`
✓ Gravação de config atômica com escrita temporária e renomeação — `scripts/utils.py` · `save_config`
✓ Finaliza o timesheet lendo a resposta JSON do Claude pela stdin e criando tarefa se necessário — `scripts/odoo_log.py` · `main`

### sagarr-shellkode/strands-sdk — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório contém um único arquivo, README.md — `README.md` · `README.md`
✗ Nenhum arquivo de código foi encontrado no resumo (trechos dos arquivos centrais vazio) — `README.md` · `README.md`
✗ Linguagens de código reportadas como nenhuma (0 bytes) — `README.md` · `README.md`
✗ Não há arquivo de licença no repositório — `README.md` · `README.md`
✗ Não há Cargo.toml nem crates, apesar de a categoria sugerir um SDK de ferramentas CLI — `README.md` · `README.md`

### sankahq/sanka-plugin — descartar

- Código: 783 arquivos, 60 KB; linguagens: mjs 6 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório é um plugin de marketplace que anexa um servidor MCP hospedado (mcp.sanka.com/mcp) via proxy mcp-remote vendido, não um cliente/servidor MCP próprio — `scripts/test-codex-mcp-manifests.mjs` · `assertCodexMcpManifest`
✓ Conteúdo real são centenas de skills em Markdown com metadados OpenAI YAML apontando para o MCP hospedado do Sanka — `scripts/sync-codex-skill-metadata.mjs` · `buildOpenAiYaml`
✓ Scripts apenas sincronizam/verificam cópias do pacote do plugin no diretório plugins/sanka — `scripts/sync-codex-package.mjs` · `syncEntry`
✓ Bridge local converte caminhos de arquivo locais em conteúdo base64 para chamadas de ferramenta MCP, com defesa contra symlink/UNC, mas é específico do Sanka — `scripts/test-local-file-bridge.mjs` · `prepareLocalFileUploadToolCall`
✓ Teste de concorrência de refresh OAuth entre dois processos do proxy mcp-remote com trava de arquivo — `scripts/test-oauth-refresh-concurrency.mjs` · `startClient`
✓ Patcher que reconstrói bundle vendido do mcp-remote aplicando correções de OAuth e sinais SIGTERM via esbuild — `scripts/rebuild-codex-mcp-remote-vendor.sh` · `setupSignalHandlers`
✓ Normalizador de histórico de prompts que reescreve links de skills no estado global do Codex — `scripts/normalize-codex-prompt-history.mjs` · `normalizePrompt`

### saurav-shakya/cli-share — descartar

- Código: 26 arquivos, 19 KB; linguagens: js 6 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada essencial; o único mecanismo potencialmente reaproveitável é a ideia de renderizar a saída ANSI/VT100 do terminal em texto limpo (para rastros ou exportação de sessões), mas o zylos é Rust e não tem requisito de compartilhamento externo em Gist.
- Já no plano: não (nada no índice cobre compartilhamento de sessão como Gist; captura de saída de agente externo já aparece em 27.9/27.10 e rastro visual em 23.9)

✓ Captura a sessão do Claude Code substituindo o binário por um wrapper que usa `script` com PTY e grava bytes crus em /tmp — `packages/claude-plugin/wrapper.sh` · `CLI_SHARE_LOG`
✓ Simulador VT100 de buffer de tela que processa LF, CR, backspace e sequências CSI (cursor A/B/C/D, erase K/J) para produzir o texto final visível — `packages/core/src/formatter.js` · `parseTerminal`
✓ Intercepta stdout em processo via monkey-patch de process.stdout.write, mantendo pass-through — `packages/core/src/capture.js` · `startCapture`
✓ Autentica GitHub por env, config local (~/.cli-share/config.json com modo 0600) ou prompt manual de PAT; device flow é placeholder que cai no prompt — `packages/core/src/auth.js` · `runDeviceFlow`
✓ Publica o conteúdo formatado como Gist via Octokit REST com visibilidade pública/privada e nome de arquivo customizável — `packages/core/src/uploader.js` · `uploadGist`
✓ Entrada CLI com modo não-interativo (--full, --range=, --public/--private), limite de 1 MB do Gist e abertura da URL no navegador — `packages/cli/bin/cli-share.js` · `main`
✓ Recorte por intervalo de linhas 1-indexado e envolvimento em bloco de código Markdown com destaque bash — `packages/core/src/formatter.js` · `applyRange`

### sbounmy/bitcoin-companies-skills — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore inteira tem 7 arquivos e nenhuma linguagem de código detectada (0 bytes de código) — `README.md` · `não há símbolos`
✗ Definido como plugin do Claude, não como biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin`
✗ Único conteúdo executável é um SKILL.md (prompt/documento, não código) — `skills/btc/SKILL.md` · `SKILL`
✗ Repositório contém apenas planos e especificações em Markdown de uma API L402 — `docs/superpowers/plans/2026-03-15-l402-agent-native-api.md` · `não há símbolos`
✗ Especificação de design sem implementação — `docs/superpowers/specs/2026-03-15-l402-agent-native-api-design.md` · `não há símbolos`
✗ Licença MIT presente, mas não cobre falta de código — `LICENSE` · `não há símbolos`
✗ Sem Cargo.toml, sem src, sem testes — nada para compilar ou reaproveitar — `.gitignore` · `não há símbolos`

### seahyc/lark-cowork-plugin — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório tem 13 arquivos e nenhuma linguagem de programação com bytes de código; todo o conteúdo é documentação em Markdown — `README.md` · `README`
✗ As skills do Lark (Base, Calendário, Contatos, Documentos, E-mail, Mensagens, Minutes, Sheets, Tasks) são apenas instruções em SKILL.md, sem implementação — `skills/lark-bitable/SKILL.md` · `SKILL.md`
✗ A configuração é um comando em Markdown (lark-setup.md), não um script executável — `commands/lark-setup.md` · `lark-setup.md`
✗ É um plugin empacotado para o Claude Code, definido por manifest e não por código — `.claude-plugin/plugin.json` · `plugin.json`

### seanmonstar/reqwest — descartar

- Código: 95 arquivos, 97 KB; linguagens: rs 40 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença MIT/Apache-2.0 (arquivos LICENSE-APACHE e LICENSE-MIT na árvore))
- Serve ao zylos: Nada como código a assimilar: é uma dependência pronta que o zylos pode usar (ex. na ferramenta http.requisitar do item 28.7), não uma fonte de mecanismos próprios. Apenas confirmar a escolha do reqwest como cliente HTTP do gateway/ferramentas.
- Já no plano: 28.7 (http.requisitar) e 28.8 cobrem a ferramenta HTTP; nada do reqwest como código é cobrido nem necessário

✓ Cliente HTTP assíncrono com builder, pooling keep-alive, TLS, proxy e cookies documentados no crate raiz — `src/lib.rs` · `ClientBuilder`
✓ Cliente assíncrono implementado sobre hyper/tower com export de Client, RequestBuilder, Response — `src/async_impl/mod.rs` · `ClientBuilder`
✓ API bloqueante paralela à assíncrona, com aviso de pânico dentro de runtime async — `src/blocking/mod.rs` · `Client`
✓ Cliente alternativo para wasm32 que usa fetch do navegador via wasm-bindgen, com AbortGuard para timeout/cancelamento — `src/wasm/mod.rs` · `AbortGuard`
✓ Cliente HTTP/3 (feature http3, marcado unstable) com pool de conexões QUIC — `src/async_impl/h3_client/mod.rs` · `H3Client`
✓ Conector configurável em camadas tower com timeout de conexão, proxy, unix socket e named pipe do Windows — `src/connect.rs` · `ConnectorBuilder`
✓ Configuração por requisição tipada via http::Extensions (ex. TotalTimeout) — `src/config.rs` · `RequestConfig`
✓ Resolução DNS plugável com implementações gai e hickory-dns — `src/dns/mod.rs` · `Resolve`

### sent1nelx/claude-activity-tracker — descartar

- Código: 27 arquivos, 69 KB; linguagens: py 7 arq., sh 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Recebe eventos de hooks do Claude Code via HTTP POST /event e grava sessões/eventos em SQLite com WAL — `src/service.py` · `_handle_event`
✓ Camada de banco com tabelas sessions/events e agregações de estatísticas por período — `src/db.py` · `get_stats`
✓ Servidor MCP em stdio que expõe ferramentas de atividade (stats, sessões, arquivos, relatório) — `src/server.py` · `tool_activity_stats`
✓ Gera dashboard HTML estático com Chart.js carregado de CDN — `src/dashboard.py` · `get_dashboard_html`
✓ Hook PreToolUse extrai file_path do tool_input e loga evento sem bloquear a execução — `hooks/pre_tool_use.py` · `_extract_file_path`
✓ Daemon Unix via fork duplo com PID file e healthcheck HTTP /health — `src/service.py` · `_daemonize`
✓ Inferência rudimentar de tipo de tarefa por proporção de contagem de ferramentas — `src/db.py` · `get_patterns`

### sentioxyz/sentio-ai-kit — descartar

- Código: 15 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore tem 15 arquivos, todos Markdown/JSON de configuração, com nenhum byte de código em nenhuma linguagem — `README.md` · `sentio-ai-kit`
✓ Workflow de CI apenas publica o pacote, sem build ou teste de código — `.github/workflows/publish-clawhub.yml` · `publish-clawhub`
✓ Skills são documentos de instruções, não implementações — `skills/sentio-processor/SKILL.md` · `sentio-processor`
✓ Sem arquivo de licença no repositório — `CLAUDE.md` · `CLAUDE`
✗ Pacote se declara como plugin do Claude (marketplace), não como biblioteca ou ferramenta — `.claude-plugin/marketplace.json` · `marketplace`
✗ Referências são apenas padrões/documentação de domínio (DeFi, migração Sui SDK) — `skills/sentio-processor/references/defi-patterns.md` · `defi-patterns`
✗ Arquivo de referência é apenas um swagger JSON, sem código executável — `skills/sentio-platform/references/openapi.swagger.json` · `openapi.swagger`

### serde-rs/serde — descartar

- Código: 361 arquivos, 167 KB; linguagens: rs 58 arq.; licença detectada: sem arquivo de licença (modelo: MIT OU Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE presentes na raiz e em cada crate))
- Serve ao zylos: nada
- Já no plano: não

✓ Define os traits centrais Serialize e Deserialize que permitem serializar estruturas Rust em qualquer formato de dados — `serde_core/src/ser/mod.rs` · `Serialize`
✓ Fornece os traits de desserialização com métodos de erro como invalid_type, unknown_field e missing_field — `serde_core/src/de/mod.rs` · `Deserializer`
✓ Derive macro procedural que gera implementações de Serialize/Deserialize em tempo de compilação — `serde_derive/src/lib.rs` · `derive_deserialize`
✓ Crate serde_core separado para permitir compilação paralela com serde_derive (melhora tempo de build) — `serde_core/src/lib.rs` · `serde_core`
✓ Suporta no_std compilando sem a biblioteca padrão — `serde/src/lib.rs` · `crate_root`
✓ Internals do derive expostos como crate separado para ferramentas de terceiros — `serde_derive_internals/lib.rs` · `internals`
✗ Suíte de testes extensa incluindo testes de UI de compilação para erros esperados — `test_suite/tests/test_de.rs` · `test_de`

### sergicoder/prism — descartar

- Código: 44 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Comandos de slash definidos como Markdown, não como código — `commands/review-pr.md` · `review-pr`
✗ A árvore inteira é composta de arquivos .md, .json e .yml; nenhum arquivo .rs, .py, .ts ou outro código-fonte — `README.md` · `PRISM`
✗ As 'skills' são apenas documentos de instruções em Markdown, uma por stack (Django, Express, Rails etc.) — `skills/stack-django/SKILL.md` · `SKILL.md`
✗ Plugin empacotado para marketplace do Claude Code, via manifestos JSON — `.claude-plugin/plugin.json` · `plugin.json`
✗ CI é apenas revisão automática com Claude, sem build nem testes de código — `.github/workflows/claude-review.yml` · `claude-review.yml`
✗ Sem bytes de código em nenhuma linguagem, conforme o cabeçalho do resumo — `CHANGELOG.md` · `CHANGELOG.md`

### serpapi/serpapi-claude-plugin — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada como código; no máximo o formato de skill em Markdown (SKILL.md + references/) já é coberto pelos itens 34.8 e 37.12 do plano.
- Já no plano: 34.8, 37.12 (skills); 28.7/28.8 já cobrem ferramenta HTTP/OpenAPI para chamar APIs externas como a SerpApi

✓ Não há nenhum arquivo de código no repositório (bytes de código: nenhuma), apenas arquivos de configuração e documentação — `README.md` · `serpapi-claude-plugin`
✗ Manifesto de plugin do Claude Code com metadados de marketplace, sem lógica executável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração MCP que aponta para o serviço externo da SerpApi via transporte remoto, não implementação local — `.mcp.json` · `.mcp.json`
✗ Skill de busca definida apenas como Markdown com instruções para o agente chamar a API web da SerpApi — `skills/search/SKILL.md` · `SKILL.md`
✗ Workflow de CI que só valida o manifesto do plugin, sem testes de código — `.github/workflows/validate.yml` · `validate.yml`
✗ Referências documentais de motores de busca e receitas, sem implementação — `skills/search/references/engines.md` · `engines.md`

### seungjaeyuu/claude-project-bootstrap — descartar

- Código: 98 arquivos, 53 KB; linguagens: py 11 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Agrega registros de status.json de testes e determina o resultado canônico mais recente por ID via mtime — `scripts/baseline_status.py` · `canonical_records`
✓ Propõe atualização do baseline comparando commits de git com padrões de arquivos de UI — `scripts/baseline_update_suggest.py` · `suggest_for_app`
✓ Verifica identificadores de acessibilidade em código SwiftUI contra esquema rígido e duplicatas entre arquivos — `scripts/check_accessibility_identifiers.py` · `validate_schema`
✓ Detecta chaves duplicadas em literais de dicionário Swift/Kotlin/TS, erro fatal em runtime no Swift — `scripts/check_dict_duplicates.py` · `check_file`
✓ Impede deploy no projeto Firebase errado resolvendo o ID ativo por .firebaserc, env e firebase use — `scripts/check_firebase_project.py` · `predeploy_check`
✓ Avisa em pre-commit quando arquivos de UI são alterados sem atualizar o baseline — `scripts/check_baseline_sync.py` · `staged_files`
✓ Valida 14 itens de SEO em HTML (title, og:, hreflang, JSON-LD) com contagem de largura coreana — `scripts/check_seo.py` · `run_checks`
✗ Plugin de marketplace do Claude Code composto de comandos em markdown e templates, não biblioteca de código — `.claude-plugin/plugin.json` · `templates/settings.json.tmpl`

### sharooncs/claude-windows-screenshot-paste — descartar

- Código: 6 arquivos, 1 KB; linguagens: ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Instala e registra um script AutoHotkey para inicialização automática no Windows, copiando-o para a pasta Startup do usuário — `skills/windows-screenshot-paste/scripts/install.ps1` · `install.ps1`
✓ Verifica se o AutoHotkey v2 está instalado e, se não, instala via winget — `skills/windows-screenshot-paste/scripts/install.ps1` · `AutoHotkey64.exe`
✓ Salva capturas de tela em $env:USERPROFILE\Pictures\Claude_Screenshots — `skills/windows-screenshot-paste/scripts/install.ps1` · `Claude_Screenshots`
✓ Mata instância existente do AutoHotkey e relança o script — `skills/windows-screenshot-paste/scripts/install.ps1` · `Stop-Process`
✗ Empacotado como plugin do Claude Code (formato .claude-plugin) — `.claude-plugin/plugin.json` · `plugin.json`
✗ Distribuído como skill para o Claude Code, não como biblioteca ou serviço — `skills/windows-screenshot-paste/SKILL.md` · `SKILL.md`

### shawncholeva/mentor — descartar

- Código: 34 arquivos, 49 KB; linguagens: sh 5 arq., ps1 4 arq., py 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: 37.3 (ganchos do laço do agente) e 32.6/35.x já cobrem hooks, curadoria de memória e aprendizado no zylos, em Rust e com governança própria

✓ Hook UserPromptSubmit chama a API Anthropic (Haiku/Sonnet) para decidir se injeta uma nota de coaching como additionalContext antes do prompt chegar ao modelo — `hooks/user-prompt-submit.ps1` · `user-prompt-submit.ps1`
✓ Hook Stop registra interações em JSONL e a cada 5 interações dispara atualização assíncrona do modelo do usuário via job em segundo plano — `hooks/stop-logger.ps1` · `stop-logger.ps1`
✓ Avaliador em Python valida e normaliza o julgamento JSON do modelo (intervene/type/message/skill_suggested) com fallback seguro — `hooks/lib/evaluate-prompt.py` · `evaluate-prompt.py`
✓ Script autoinstala binário estático do jq por curl/wget com detecção de SO e arquitetura antes dos hooks rodarem — `hooks/lib/bootstrap-jq.sh` · `bootstrap-jq.sh`
✓ Instalador Windows semeia config em ~/.claude/coaching e troca hooks.json pela variante PowerShell — `install.ps1` · `install.ps1`
✓ Variante bash do avaliador usa claude -p com resolução de PATH e categorias de fricção (vague_request, wrong_approach etc.) — `hooks/lib/evaluate-prompt.sh` · `evaluate-prompt.sh`
✓ Dispatcher genérico de hooks no Windows que executa <hook-name>.ps1 pelo nome recebido — `hooks/run-hook.ps1` · `run-hook.ps1`
✗ Maioria do repositório é documentação de planos/specs do superpowers, não código de produto — `docs/superpowers/specs/2026-04-04-mentor-v3.2-design.md` · `2026-04-04-mentor-v3.2-design.md`

### shaxbozaka/hunaras-mcp — descartar

- Código: 39 arquivos, 15 KB; linguagens: ts 28 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (27A já cobre servidor MCP; 27.2 transporte stdio; 27.3 ferramentas com aprovação)

✓ Servidor MCP via SDK oficial com transporte stdio e autenticação por chave de API antes de registrar ferramentas — `src/index.ts` · `StdioServerTransport`
✓ Camada HTTP simples com Bearer token e classe de erro com flag upgradeRequired — `src/api.ts` · `ApiError`
✓ Autenticação valida prefixo da chave e busca o usuário na API antes de montar o servidor — `src/auth.ts` · `authenticateApiKey`
✓ Registro condicional de ferramentas por papel do usuário (employer vs candidate) — `src/tools.ts` · `registerTools`
✓ Ferramenta de candidatura com validação zod e formatação de resposta em Markdown — `src/tools/candidate/apply-to-job.ts` · `registerApplyToJob`
✓ Ferramenta de busca de vagas com formatação de resultados em texto — `src/tools/candidate/search-jobs.ts` · `registerSearchJobs`
✓ Tool de recrutador para convidar candidato via POST na API — `src/tools/employer/invite-candidate.ts` · `registerInviteCandidate`

### shdowofdeath/claude-code-music — descartar

- Código: 13 arquivos, 21 KB; linguagens: sh 3 arq.; licença detectada: MPL-2.0 (modelo: MPL-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Consulta a faixa tocando no Spotify via AppleScript no macOS e playerctl/dbus no Linux para uma status line — `scripts/now-playing.sh` · `get_track_macos`
✓ Feedback por áudio TTS usando say no macOS e espeak/spd-say no Linux, com preferência em arquivo YAML — `scripts/speak.sh` · `speak`
✓ Cliente OAuth completo da API do Spotify em bash: callback em servidor HTTP local do Python, troca e refresh de tokens salvos em JSON — `scripts/spotify.sh` · `do_auth`
✓ Renovação automática do token quando falta menos de 60 s para expirar e retry após 401 — `scripts/spotify.sh` · `refresh_token`
✓ Comandos de controle de reprodução e playlists via chamadas curl com Bearer token — `scripts/spotify.sh` · `spotify_api`
✓ Skill em Markdown com preferências do usuário, sem código executável — `skills/music/SKILL.md` · `preferences-template`
✗ Hooks configurados para tocar áudio em eventos do Claude Code (incl. fim de tarefa) — `hooks/hooks.json` · `music-setup`

### shidoyu/scout — descartar

- Código: 66 arquivos, 22 KB; linguagens: sh 2 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de essencial: busca e fetch web já são cobertos pelas ferramentas http/rastreador e pelo F28B do zylos. O padrão de estado persistente do hook de onboarding e o bypass leve de bot detection via Chrome do usuário são triviais e não justificam garimpo.
- Já no plano: 28.7, 28.8 (ferramenta HTTP/OpenAPI), 34.6 (operações de leitura em sites), 37.3 (ganchos do laço do agente)

✓ Script de setup que mescla chaves de API de servidores MCP (Exa, Jina Reader) no .mcp.json e instala Playwright num venv — `tools/setup.sh` · `MCP_JSON`
✓ Controle de Chrome já aberto via CDP (porta 9222) com subcomandos snapshot, screenshot, evaluate e navigate — `tools/browser-control.py` · `connect_cdp`
✓ Fetch local de página com Chrome headless, contorno de detecção de bot e perfil persistente com permissão 0700 — `tools/fetch-page.py` · `fetch`
✓ Hook de sessão que injeta contexto de setup/onboarding com estado persistente e reoferta após 7 dias — `hooks/session-start.sh` · `STATE_DIR`
✓ Total de 2 arquivos Python e 2 shell (22 KB), todo o resto é README traduzido, assets e templates de issue — `tools/fetch-page.py` · `main`
✗ Skills de fetch e search como documentação instrutiva, não código executável — `skills/fetch/SKILL.md` · `SKILL`

### shiftleftsecurity/claude-plugins — descartar

- Código: 45 arquivos, 430 KB; linguagens: js 8 arq., cjs 5 arq., sh 4 arq., mjs 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: 37.3 (ganchos do laço do agente), 37.12 (skills) e 32.9/35.4 (integridade/assinatura de plugins) já cobrem o mecanismo; o scanner é produto fechado

✓ Handler de hook do Claude Code é um bundle minificado de vendor (sem structure reaproveitável; só helpers genéricos como validações de tipo) — `plugins/harness-sast-and-sca/handlers/claude-code-hook-handler.js` · `TypeError`
✓ Barramento de hooks com estado persistente por sessão/workspace em state.json, com trava O_EXCL e comandos suppress-on/suppress-off/clear-session/status — `plugins/harness-sast-and-sca/handlers/hook-bus.js` · `suppressStopFollowup`
✓ Busca o diretório de dados nas variáveis SL_HOME/SHIFTLEFT_HOME e resolve workspace por CLAUDE_PROJECT_DIR/DEVIN_PROJECT_DIR — `plugins/harness-sast-and-sca/handlers/hook-bus.js` · `SHIFTLEFT_HOME`
✓ CLI separada para ligar/desligar a supressão de follow-up do hook Stop, com modo --strict — `plugins/harness-sast-and-sca/handlers/hook-followup-suppress.js` · `hook-followup-suppress`
✓ Handler PreToolUse é majoritariamente a biblioteca semver embutida (comparação de versões), não lógica de varredura própria — `plugins/harness-sast-and-sca/handlers/claude-code-pretooluse-handler.js` · `compareIdentifiers`
✓ Handler Stop também repete o mesmo bundle de semver do npm — `plugins/harness-sast-and-sca/handlers/claude-code-stop-handler.js` · `SemVer`
✓ Plugin declara servidor MCP e hooks via JSON de configuração do Claude Code (formato de plugin, não biblioteca) — `plugins/harness-sast-and-sca/hooks/hooks.json` · `hooks`
✗ Skills são Markdown de instruções + scripts shell de gluing ao scanner; sem mecanismo de código próprio — `plugins/harness-sast-and-sca/skills/scan/run-scan.sh` · `run-scan`

### siliconbrokers/genesis-governance-claude — descartar

- Código: 24 arquivos, 244 KB; linguagens: ts 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório tem só 24 arquivos, sendo 2 TypeScript; todo o conteúdo de governança é Markdown de skill, não código — `package.json` · `scripts`
✓ O script de teste valida invariantes textuais do SKILL.md (presença de cabeçalhos como '## PHASE 2 — CONSTITUTION' e campos de checkpoint), não testa comportamento de software — `scripts/test-genesis-governance.ts` · `checkAll`
✓ Função que concatena os 6 arquivos de fase como 'fonte da verdade' textual para as checagens — `scripts/test-genesis-governance.ts` · `readAllDocs`
✓ Smoke test verifica apenas se templates contêm marcadores de string (ex.: 'CONFORME', 'PARCIALMENTE_CONFORME', 'NO_CONFORME') dentro dos Markdowns — `scripts/smoke-test-genesis.ts` · `smoke`
✓ Mecanismo central é um arquivo de checkpoint (genesis-checkpoint.json) com campo last_completed para retomar fases — é instrução em prompt, não runtime — `skills/genesis-governance/SKILL.md` · `genesis-checkpoint.json`
✓ Validação de campo de checkpoint é busca de substring no texto do skill, não validação de schema executável — `scripts/smoke-test-genesis.ts` · `SmokeResult`
✓ Define um circuito de saída de emergência escrevendo incomplete.md, também como instrução de prompt com gate textual ('hard gate') — `scripts/test-genesis-governance.ts` · `results`

### simonediroma/claude-ghost-writer — descartar

- Código: 79 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada técnico: é conteúdo de prompts, não mecanismo. No máximo inspiração para a estrutura de skills em arquivos (já coberta pelo F37.12).
- Já no plano: F37.12 (skills completas em arquivo) já cobre o único padrão aproveitável

✓ Repositório sem bytes de código em nenhuma linguagem; todos os 79 arquivos são Markdown, JSON de metadados ou imagens — `README.md` · `claude-ghost-writer`
✓ Mecanismo inteiro baseado em skills como arquivos de instruções SKILL.md para o Claude Code (escrita, revisão, exportação) — `skills/write/SKILL.md` · `write`
✓ Único arquivo de automação é o workflow de release do GitHub, sem lógica de produto — `.github/workflows/release.yml` · `release`
✓ Metadados de distribuição como plugin do marketplace do Claude Code, sem função no zylos — `.claude-plugin/plugin.json` · `plugin`
✗ Personas definidas apenas como texto de prompt (leitor-alvo, editor, leitor hostil), sem implementação — `personas/domain-expert.md` · `domain-expert`
✗ Presets de livro como Markdown de configuração narrativa, não código — `presets/fiction.md` · `fiction`
✗ Estado do projeto e memória mantidos em arquivos Markdown na própria árvore (part-template, session-template), sem daemon nem API — `sessions/session-template.md` · `session-template`

### simons-plugins/indigo-claude-plugin — descartar

- Código: 337 arquivos, 81 KB; linguagens: py 69 arq., js 1 arq., c 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.2/37.12 (instruções e skills) já cobrem o padrão de skills; nada do domínio Indigo serve ao zylos

✓ Hook SessionStart que só verifica versão nova em cache e emite systemMessage, sem lógica de atualização — `hooks/check-update.js` · `refreshCacheInBackground`
✓ Script que baixa llms.txt/llms-full.txt e fatia a documentação oficial do Indigo em Markdown vendorizado com versão fixada e checagem de drift — `tools/refresh_canonical.py` · `split_full`
✓ Script utilitário macOS que gera arquivos .textClipping (binary plist NSKeyedArchiver) a partir de XML de Control Pages do Indigo — `tools/create_clipping.py` · `create_text_clipping`
✓ Template de plugin Python para o Indigo com ciclo de vida (startup/shutdown/runConcurrentThread) e callbacks de dispositivo — `snippets/plugin-base-template.py` · `Plugin`
✓ A maior parte do código é vendorizado de terceiros (jinja2, yaml, dicttoxml) dentro de exemplos do SDK do Indigo — `sdk-examples/Example HTTP Responder.indigoPlugin/Contents/Server Plugin/jinja2/runtime.py` · `Context`
✗ Plugin de Claude Code para o Indigo, composto de comandos em Markdown, hooks JS e skills documentais, sem código de runtime do agente — `.claude-plugin/plugin.json` · `plugin.json`

### simplyprint/simplyprint-claude-plugin — descartar

- Código: 23 arquivos, 22 KB; linguagens: ps1 3 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — são wrappers HTTP de uma API proprietária de impressão 3D; o padrão stdout-máquina/stderr-humano já é prática comum e o zylos não tem e nem planeja integração com impressoras.
- Já no plano: não

✓ Script que inicia impressão via POST no endpoint printers/actions/CreateJob, com upload prévio opcional do arquivo local e saída JOB_ID=<n> por impressora — `plugins/simplyprint/scripts/print.sh` · `sp_parse_job_ids`
✓ Versão PowerShell do mesmo fluxo de impressão, parseando FILE_ID da saída do upload e montando payload com file_id/queue_file/filesystem — `plugins/simplyprint/scripts/print.ps1` · `Get-SpJobIds`
✓ Upload de arquivo local para files.simplyprint.io via multipart (curl --form), retornando exatamente FILE_ID=<hash hex> no stdout — `plugins/simplyprint/scripts/upload.sh` · `sp_parse_files_api_id`
✓ Upload equivalente em PowerShell 7 usando Invoke-RestMethod -Form, com extração defensiva do id de arquivo de várias formas de resposta — `plugins/simplyprint/scripts/upload.ps1` · `Get-SpFilesApiId`
✓ Biblioteca compartilhada bash com helpers de validação de argumentos, URLs padrão e parsers de id de fila/impressão via grep/sed — `plugins/simplyprint/scripts/lib/common.sh` · `sp_require_file`
✓ Biblioteca compartilhada PowerShell com extração recursiva de ids de job/fila, incluindo desempacotamento de envelopes data/result/item — `plugins/simplyprint/scripts/lib/common.ps1` · `Get-SpQueueItemId`
✓ Truncagem de corpo de erro a 500 caracteres para diagnóstico sem poluir a saída — `plugins/simplyprint/scripts/lib/common.ps1` · `Get-SpTruncated`
✓ Plugin Claude com skills em Markdown (farm-status, pause-all, queue-print etc.) que apenas orquestram esses scripts — `plugins/simplyprint/scripts/print.ps1` · `Stop-SpScript`

### sindresorhus/is-docker — descartar

- Código: 13 arquivos, 3 KB; linguagens: js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente; a ideia de detectar ambiente de container checando /.dockerenv, /proc/self/cgroup e /proc/self/mountinfo já é conhecida e o plano do zylos já cobre sandbox Docker/Podman (F17.2) sem depender de detecção externa.
- Já no plano: não (F17.2 e 13.3 já tratam Docker no zylos sem precisar disso)

✓ Detecta Docker verificando a existência do arquivo /.dockerenv com fs.statSync — `index.js` · `hasDockerEnv`
✓ Verifica se /proc/self/cgroup contém 'docker' lendo o arquivo como texto — `index.js` · `hasDockerCGroup`
✓ Verifica /proc/self/mountinfo por '/docker/containers/' — `index.js` · `hasDockerMountInfo`
✓ Função principal exporta detecção com cache lazy via ??= — `index.js` · `isDocker`
✓ Testes usam esmock para mockar node:fs e validar os três caminhos de detecção — `test.js` · `test`
✓ Projeto JavaScript com testes Node, não Rust; sem mecânica além da checagem de arquivos — `package.json` · `test`
✗ Possui CLI mínimo (bin de pacote) — `cli.js` · `cli.js`

### sindresorhus/is-wsl — descartar

- Código: 13 arquivos, 5 KB; linguagens: js 2 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente — é JavaScript/npm, e o mecanismo (checar 'microsoft' em /proc/version, WSLInterop, /run/WSL, excluir container) já está previsto no item 17.6 do plano como executor WSL2 em Rust. Serve apenas como referência de heurísticas de detecção ao implementar crates/zylos-sandbox/src/wsl.rs.
- Já no plano: 17.6 (executor WSL2, crates/zylos-sandbox/src/wsl.rs) e 17.8 (diagnóstico de executores)

✓ Função que retorna false fora de Linux e detecta WSL via os.release contendo 'microsoft' — `index.js` · `isWsl`
✓ Detecção por leitura de /proc/version procurando 'microsoft' — `index.js` · `isWsl`
✓ Fallback para kernels customizados checando /proc/sys/fs/binfmt_misc/WSLInterop e /run/WSL — `index.js` · `isWsl`
✓ Exclui falso positivo quando o Linux do WSL roda dentro de container, usando o pacote is-inside-container — `index.js` · `isWsl`
✓ Exporta valor já avaliado em produção e função lazy quando __IS_WSL_TEST__ está definido — `index.js` · `isWsl`
✓ Testes cobrem WSL 1, WSL 2, kernel customizado, /run/WSL e container, com mocks de fs/os via esmock — `test.js` · `requireFresh`

### sindresorhus/open — descartar

- Código: 15 arquivos, 22 KB; linguagens: js 2 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: o zylos já abre deep links `zylos://` e o desktop Tauri (F19) tem APIs nativas de shell; no máximo serve como referência de edge cases de spawn no Windows/WSL, que o item 17.6/17.10 já cobre.
- Já no plano: não

✓ Abre alvos com o launcher nativo por plataforma: `open` no macOS, PowerShell `Start-Process` no Windows/WSL e `xdg-open` no Linux, com xdg-open local incluído no pacote — `index.js` · `baseOpen`
✓ Resolve navegador padrão e mapeia IDs de bundle para nomes de apps, adicionando flags de janela privada (incognito/private/inPrivate) e erro explícito para Safari — `index.js` · `apps`
✓ Função separada para abrir um app por nome com argumentos validados (rejeita name inválido e argumentos não-array) — `index.js` · `openApp`
✓ Tenta uma lista de apps em ordem e agrega os erros quando todos falham — `index.js` · `tryEachApp`
✓ Trata WSL: detecta se PowerShell é acessível, converte caminhos Linux em Windows e evita usar integração Windows dentro de contêiner/SSH — `index.js` · `canAccessPowerShell`
✓ Trabalho fino de ciclo de vida de subprocesso: aguarda o evento spawn antes de resolver, faz unref e cobre caso do Windows em que o processo filho que sai cedo mata o PowerShell (regressão #367) — `test.js` · `childProcess`
✓ Declarações de tipo testadas com tsd para as assinaturas de open e opções — `index.test-d.ts` · `expectType`

### sinzed/taskpilot — descartar

- Código: 31 arquivos, 46 KB; linguagens: ts 11 arq., py 10 arq.; licença detectada: LICENSE: ## License  (modelo: LICENSE existe, mas o trecho não indica a licença específica)
- Serve ao zylos: nada
- Já no plano: não (navegação/visual e execução visual já cobertos de forma mais robusta por outras fases, ex.: F17 e itens de navegador/desktop)

✗ Usa Puppeteer com plugin stealth e cookies persistidos para automatizar o chat do ChatGPT/Claude na web, não API oficial — `src/Browcore.ts` · `Browcore.init`
✗ Digita prompts no seletor '#prompt-textarea' e extrai a resposta lendo o último elemento 'pre' da página — `src/OpenAiBrowser.ts` · `OpenAiBrowser.generateContent`
✗ Faz upload de captura de tela como imagem no chat para o modelo analisar — `src/ClaudeBrowser.ts` · `ClaudeBrowser.uploadScreenshot`
✗ Divide a tela em grades e pede ao modelo os números das células que contêm o alvo do clique, refinando recursivamente — `src/task-manager.ts` · `TaskManager.extractCells`
✗ Calcula vizinhos de uma célula na grade (8 direções) para re-captura mais fina — `src/task-manager.ts` · `TaskManager.getNeighbours`
✗ Chama scripts Python externos via child_process para gerar a grade sobre a captura — `src/GridService.ts` · `GridService.takeScreenshotIfNotExist`
✗ Conversão de JSON da resposta do modelo feita por regex frágil com múltiplas passadas de escape — `src/HelperService.ts` · `HelperService.escapeInnerQuotes`
✗ O 'resolve' retorna sempre {x:0,y:0} — o pipeline não calcula coordenadas reais de clique; é um experimento incompleto — `src/task-manager.ts` · `TaskManager.resolve`
