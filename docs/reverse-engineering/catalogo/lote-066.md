# Catálogo — lote 066

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 6 · descartar 42 · indisponível 2 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [onebrain-ai/onebrain-cli](https://github.com/onebrain-ai/onebrain-cli) | garimpar | CLI Rust real e bem testada de vault de notas para Claude Code, com motor de busca híbrida local, scheduler multiplataforma e camada de otimização/cache de tokens — mecanismos concretos que o plano cobre em grande parte, mas com detalhes reaproveitáveis. |
| 2 | [oryband/claude-code-auto-approve](https://github.com/oryband/claude-code-auto-approve) | garimpar | Hook real e testado que decompõe comandos Bash compostos via AST do shfmt e decide allow/deny por segmento — mecanismo concreto de segurança de aprovação que o plano cobre só parcialmente (32.2, 37.4). |
| 3 | [paul-gauthier/aider](https://github.com/paul-gauthier/aider) | garimpar | Código real e maduro de agente de código em Python; não é portável direto (zylos é Rust), mas tem mecanismos concretos que o plano só cobre genericamente (repomap com tree-sitter, formatos de edição, watcher de arquivos). |
| 4 | [penguinmiaou/claude-channel-whatsapp](https://github.com/penguinmiaou/claude-channel-whatsapp) | garimpar | MCP server real e funcional (TypeScript/Bun) que liga WhatsApp ao Claude Code, com gate de acesso por pareamento/allowlist — mecanismo concreto de canal que o plano só menciona de forma genérica em canais. |
| 5 | [pixel-directive-llc/godot-lsp-bridge](https://github.com/pixel-directive-llc/godot-lsp-bridge) | garimpar | Proxy TCP↔stdio de LSP real e bem testado em Rust, com interceptação de mensagens JSON-RPC e diagnósticos sintetizados; mecanismo reaproveitável, embora o domínio (Godot) seja específico. |
| 6 | [promptromp/python-remote-debug-skill](https://github.com/promptromp/python-remote-debug-skill) | garimpar | Dois scripts Python pequenos e funcionais de depuração remota (threads e greenlets via sys.remote_exec), úteis como skill de diagnóstico, mas escopo estreito |
| 7 | [officecli/officecli](https://github.com/officecli/officecli) | descartar | Sem código real: o repositório é só scripts de instalação/configuração (bash) e skills em Markdown que empacotam um binário fechado baixado de outro repo, dependente de serviço SaaS pago; nada implementado que o zylos possa reaproveitar. |
| 8 | [oh-da/dataink](https://github.com/oh-da/dataink) | descartar | É um plugin Claude de skills/docs para visualização de dados (paletas, contraste WCAG, RTL), sem relação com agentes de IA/gateway/CLI do zylos; só tem 4 scripts Python utilitários. |
| 9 | [ojusave/eventsubscriptionplayground](https://github.com/ojusave/eventsubscriptionplayground) | descartar | Playground JavaScript/Node de webhooks do Zoom, sem licença, sem relação com os agentes Rust do zylos; o plano já cobre webhooks/SOAR (21.2, 34.12) com mecânica própria. |
| 10 | [omacatl94/smart-compact](https://github.com/omacatl94/smart-compact) | descartar | Projeto minúsculo (6 arquivos, ~1 KB, só um script shell) que injeta contexto de sessão anterior no Claude Code via hook; sem mecanismo reaproveitável para o zylos. |
| 11 | [omrajguru05/hig-compliance-auditor](https://github.com/omrajguru05/hig-compliance-auditor) | descartar | Não há código real: só Markdown de skill/monitoria HIG e um install.sh que baixa esses arquivos; nada compilável ou mecanismo reaproveitável. |
| 12 | [oopsyz/linkedin-scam-detector](https://github.com/oopsyz/linkedin-scam-detector) | descartar | Sem nenhum código: só arquivos de documentação/markdown e configuração de plugin Claude, nada executável. |
| 13 | [openai/openai-openapi](https://github.com/openai/openai-openapi) | descartar | Repositório sem código executável: é apenas a especificação OpenAPI em YAML/JSON da API da OpenAI, nada em Rust ou mecanismo reaproveitável. |
| 14 | [openclaw/slacrawl](https://github.com/openclaw/slacrawl) | descartar | Rastreador/importador de arquivos do Slack em Go, sem relação com agentes de IA do zylos |
| 15 | [opentriangle/opentriangle-plugin](https://github.com/opentriangle/opentriangle-plugin) | descartar | Servidor MCP em Python trivial (client HTTP via FastMCP) de um serviço de agendamento externo, sem mecanismo reaproveitável e fora do escopo do zylos. |
| 16 | [openzeppelin/cairo-contracts](https://github.com/openzeppelin/cairo-contracts) | descartar | Biblioteca de contratos inteligentes em Cairo/Starknet (ERC20, governança, contas) — domínio blockchain, sem relação com agentes de IA em Rust do zylos. |
| 17 | [orinachum/onboarding-claude-code](https://github.com/orinachum/onboarding-claude-code) | descartar | Site de documentação/tutorial sobre Claude Code com scripts shell pequenos de gamificação e automação de PR; nada reaproveitável para o código Rust do zylos. |
| 18 | [ornelaseduardo/doom](https://github.com/ornelaseduardo/doom) | descartar | É um design system React/TypeScript (componentes de UI, Storybook, renderizador A2UI), sem relação com agentes de IA, Rust ou ferramentas de CLI; a categoria antiga FERRAMENTAS_CLI não corresponde ao código. |
| 19 | [pablokohan30-ux/biocharpro-claude-plugin](https://github.com/pablokohan30-ux/biocharpro-claude-plugin) | descartar | Não há código real: 9 arquivos, nenhum byte de código, apenas JSON de manifesto, Markdown de skills e docs; nada mecanicamente reaproveitável ao zylos. |
| 20 | [pallets/click](https://github.com/pallets/click) | descartar | Biblioteca Python madura de construção de CLIs (decoradores, parser, termui), sem mecanismo reaproveitável para o núcleo Rust do zylos, que já tem CLI própria no plano. |
| 21 | [pallets/jinja](https://github.com/pallets/jinja) | descartar | Motor de templates Python (Jinja2), código real mas sem relação com agentes de IA em Rust nem com qualquer fase do plano zylos. |
| 22 | [patchline-ai/aria](https://github.com/patchline-ai/aria) | descartar | É um plugin de skills em Markdown para Claude Code/Cursor com dois scripts TS de validação/smoke-test apontando para um MCP remoto de SaaS; sem engine reaproveitável para o zylos. |
| 23 | [petarstoev02/shipnote](https://github.com/petarstoev02/shipnote) | descartar | Não é Rust nem ferramenta de CLI no sentido da categoria: são 4 scripts shell de wrapper do curl para a API do Threads, mais skills em Markdown — nada aproveitável ao zylos. |
| 24 | [petro-nazarenko/mobile-skills](https://github.com/petro-nazarenko/mobile-skills) | descartar | Sem código real: apenas Markdown de skills React Native, docs e um shell de teste; nada executável nem reaproveitável ao zylos. |
| 25 | [phamvuhoang/muapi-marketing-video-plugin](https://github.com/phamvuhoang/muapi-marketing-video-plugin) | descartar | Servidor MCP em TypeScript que encapsula APIs pagas de geração de mídia (MuAPI) — fino, sem mecanismo reaproveitável e sem licença. |
| 26 | [phosphor-icons/core](https://github.com/phosphor-icons/core) | descartar | Biblioteca de ícones SVG (assets e tooling TS para catalogar/verificar ícones), sem qualquer mecanismo de agente, gateway ou execução útil ao zylos. |
| 27 | [phosphor-icons/react](https://github.com/phosphor-icons/react) | descartar | Biblioteca de ícones React gerada automaticamente; nada relacionado a agentes, CLI ou qualquer mecanismo do zylos. |
| 28 | [pierre-louis242/dep-env-awareness](https://github.com/pierre-louis242/dep-env-awareness) | descartar | Sem nenhum código: 4 arquivos, apenas um plugin Claude (plugin.json) com um SKILL.md em Markdown, zero bytes de código em qualquer linguagem. |
| 29 | [piyushgarg-dev/tally-erp-skill](https://github.com/piyushgarg-dev/tally-erp-skill) | descartar | CLI em Go específica do ERP TallyPrime (gateway XML local, porta 9000) com cache CSV consultável; é um skill de domínio para um sistema alheio ao zylos, sem mecanismo reaproveitável que o plano não cubra. |
| 30 | [planetscale/claude-plugin](https://github.com/planetscale/claude-plugin) | descartar | Repositório essencialmente documental: skills em Markdown vendidas de outros repos com um script de sincronização em shell; não há código mecânico reaproveitável ao zylos. |
| 31 | [playbooktv/rayden-ui-design-skill](https://github.com/playbooktv/rayden-ui-design-skill) | descartar | Não há código real: só arquivos Markdown de skills/prompts de design de UI (13 arquivos, zero bytes de código, nenhum trecho de código retornado). |
| 32 | [polyfill-rs/is_terminal_polyfill](https://github.com/polyfill-rs/is_terminal_polyfill) | descartar | Polyfill minúsculo (1 arquivo, ~1.5 KB) que só repassa `std::io::IsTerminal` para MSRVs antigas; o zylos não tem necessidade disso e o plano já não cobre nada aqui porque não há nada a cobrir. |
| 33 | [polymarket/py-clob-client](https://github.com/polymarket/py-clob-client) | descartar | Cliente Python de trading no CLOB da Polymarket, com assinatura EIP-712/HMAC e RFQ; domínio de mercado de previsões é alheio ao zylos e nada do mecanismo é reaproveitável pelo plano. |
| 34 | [posthog/ai-plugin](https://github.com/posthog/ai-plugin) | descartar | É um plugin de hooks/scripts em bash+Python para telemetria do Claude Code/Codex no PostHog (nuvem) e um portão de permissão para o MCP do próprio PostHog; não é Rust nem mecanismo que o plano do zylos não cubra melhor. |
| 35 | [privatenumber/get-tsconfig](https://github.com/privatenumber/get-tsconfig) | descartar | Biblioteca TS utilitária de resolução de tsconfig sem relação com os mecanismos de agente do zylos; nenhuma capacidade nova e reaproveitável. |
| 36 | [prontonlp/prontonlp-plugin](https://github.com/prontonlp/prontonlp-plugin) | descartar | Repositório sem nenhum código real: só Markdown (skills/agents para Claude Plugin), zero bytes de código em nenhuma linguagem. |
| 37 | [public-transport/hafas-client](https://github.com/public-transport/hafas-client) | descartar | Cliente JavaScript especializado em APIs de transporte público (HAFAS), domínio totalmente alheio ao zylos; o único padrão aproveitável (perfis plugáveis com parsers hooks) já é coberto pelas fases de provedores/ferramentas do plano. |
| 38 | [pydantic/logfire-claude-plugin](https://github.com/pydantic/logfire-claude-plugin) | descartar | Repositório sem nenhum código real: são só 4 arquivos de configuração/documentação (plugin.json, .mcp.json, LICENSE, README.md), nenhum trecho de código e nenhuma linguagem com bytes de código. |
| 39 | [pyenv/pyenv](https://github.com/pyenv/pyenv) | descartar | Gerenciador de versões de Python em shell/Bash sem qualquer relação com agentes de IA, gateway, sandbox, memória ou coordenação de agentes do zylos. |
| 40 | [pypa/wheel](https://github.com/pypa/wheel) | descartar | Ferramenta madura de empacotamento Python (.whl), sem relação com agentes de IA em Rust nem mecanismo reaproveitável pelo zylos. |
| 41 | [quantuminkdev/claude-discord-status](https://github.com/quantuminkdev/claude-discord-status) | descartar | Plugin de Rich Presence no Discord para sessões do Claude Code (TypeScript/Node), nicho de cosmética de status sem relação com gateway de modelos, agentes, sandbox ou coordenação do zylos. |
| 42 | [querit-ai/claude-querit](https://github.com/querit-ai/claude-querit) | descartar | Não há código real: só Markdown, JSON de metadados e skill descritiva, sem nenhum arquivo com código executável (0 bytes de código) |
| 43 | [quinn-rs/quinn](https://github.com/quinn-rs/quinn) | descartar | Biblioteca QUIC madura e bem escrita, mas é uma dependência de transporte de rede, não um mecanismo de agente de IA; o plano já resolve acesso remoto/rede com iroh (32.12) e nada aqui é código assimilável pelo zylos. |
| 44 | [qwwzdyj/hackflow-ppt-skill](https://github.com/qwwzdyj/hackflow-ppt-skill) | descartar | Skill Python de geração de slides PPTX via imagens geradas por API de imagem, sem relação com agentes Rust, gateway, sandbox, MCP ou qualquer fase do plano do zylos. |
| 45 | [rahilp/second-brain-browser-extension](https://github.com/rahilp/second-brain-browser-extension) | descartar | Extensão de navegador JS/WXT que só faz POST de captura de página para um Cloudflare Worker externo; sem Rust, sem mecanismo reaproveitável e sem relação com agentes/gateway do zylos. |
| 46 | [rationaleyes/claude-business-plugins](https://github.com/rationaleyes/claude-business-plugins) | descartar | Repositório sem nenhum código: são apenas prompts, skills e documentação em Markdown para plugins de negócio de marketing (ciências da vida) do Claude, sem mecanismo executável. |
| 47 | [rayanht/metal-lsp](https://github.com/rayanht/metal-lsp) | descartar | Extensão VS Code em TypeScript que faz o clangd entender shaders Metal via stubs de headers; não tem código Rust nem mecanismo aplicável ao núcleo de agentes do zylos. |
| 48 | [redhat-developer/vscode-java](https://github.com/redhat-developer/vscode-java) | descartar | Extensão VS Code em TypeScript que só faz cliente do Eclipse JDT LS (Java); nada de Rust nem mecanismo reaproveitável ao zylos além de padrões já cobertos pelo plano. |
| 49 | [packages/githubcli-archive-keyring.gpg](https://github.com/packages/githubcli-archive-keyring.gpg) | indisponível | repositório inexistente ou privado |
| 50 | [repos/cli](https://github.com/repos/cli) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### onebrain-ai/onebrain-cli — garimpar

- Código: 497 arquivos, 370 KB; linguagens: rs 244 arq., sh 3 arq., js 2 arq., py 2 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE presentes; o resumo inicial dizia 'sem licença', mas os arquivos existem na árvore))
- Serve ao zylos: O motor onebrain-search é uma referência madura para o F22 (BM25+RRF+embeddings locais com metadados em redb em vez de sqlite-vec) e a telemetria/cache de tokens do onebrain-token dá detalhes concretos para os itens 25.2 e 37.7. O scheduler multiplataforma com snapshots também confirma o desenho do F20.3.
- Já no plano: F22 (22.1–22.3), 25.2, 37.7, F20 (20.3), F27.2 — grande parte coberta; só detalhes de invalidação de cache e telemetria de ganho são adicionais

✓ Motor de busca local totalmente em Rust que indexa só Markdown, com chunking por títulos, BM25 (tantivy), embeddings fastembed e fusão RRF, mais store vetorial mmap e metadados em redb — `crates/onebrain-search/src/engine.rs` · `rrf_fuse`
✓ Validação de saúde do índice léxico que detecta reconstrução pendente e excesso de documentos no tantivy versus metadados de chunks — `crates/onebrain-search/src/engine.rs` · `LexHealth`
✓ Cache de memoização de resultados de busca invalidado por contador de geração monotônico gravado atomicamente a cada reindexação, com id de instância para evitar colisão após rebuild — `crates/onebrain-search/src/engine.rs` · `GENERATION_KEY`
✓ Scheduler que gera arquivos de serviço para launchd, systemd e schtasks com testes de snapshot dos unit/timer/plist/xml gerados — `crates/onebrain-core/src/scheduler/systemd.rs` · `systemd`
✓ Otimização de tokens como transformações puras com escada de níveis, backstop 'never_worse' e telemetria de ganho em JSONL com rollup em redb — `crates/onebrain-token/src/lib.rs` · `never_worse`
✓ Servidor MCP via stdio que expõe as ferramentas de busca do vault como comando de topo do CLI — `crates/onebrain-cli/src/cli.rs` · `Mcp`
✓ Resolução de token de sessão a partir do PID ancestral do Claude Code com limpeza de estado obsoleto para o sistema de checkpoints — `crates/onebrain-cache/src/lib.rs` · `resolve_session_token`
✓ CLI com envelope de saída canônico text/json/yaml, códigos de erro estáveis e mapeamento centralizado de código de saída — `crates/onebrain-cli/src/main.rs` · `error_code_and_message`

### oryband/claude-code-auto-approve — garimpar

- Código: 11 arquivos, 12 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O parser de comandos compostos (shfmt AST + extração de sub-comandos, incluindo bash -c aninhados e strips de env vars) serviria ao classificador de risco de comandos do item 34.1 e ao modo de permissões nomeadas do 37.4: permitir aprovar/negar por segmento em vez de por comando inteiro. É shell script, então seria reimplementado em Rust, mas a lógica e os casos de teste bats são diretamente portáveis.
- Já no plano: parcial: 32.2 (revisor automático de aprovações), 34.1 (classificador de risco de comando), 37.4 (modos de permissão); nenhum cobre decomposição de comandos compostos por segmento

✓ Hook PreToolUse que aprova ou nega automaticamente comandos Bash compostos emitindo JSON de decisão de permissão — `approve-compound-bash.sh` · `approve`
✓ Carrega listas de prefixos allow/deny dos arquivos settings.json global e do repositório, extraindo padrões Bash(...) com jq — `approve-compound-bash.sh` · `load_prefixes`
✓ Decompõe comandos compostos (pipes, chains, subshells, substituição de comando) num AST via shfmt -tojson e extrai cada sub-comando com jq — `approve-compound-bash.sh` · `parse_compound`
✓ Recursivamente expande bash -c / sh -c aninhados e, se o parse interno falhar, emite o wrapper para checagem manual — `approve-compound-bash.sh` · `find_cmd_substs`
✓ Nega ativamente compostos com segmento na deny list e cai para o prompt nativo em comandos desconhecidos — `approve-compound-bash.sh` · `any_denied`
✓ Remove atribuições de variáveis de ambiente antes de casar prefixos, evitando bypass por VAR=val cmd — `approve-compound-bash.sh` · `strip_env_vars`
✓ Tem modo parse standalone que extrai comandos de texto puro, reutilizável fora do Claude Code — `approve-compound-bash.sh` · `is_allowed`
✗ Testes reais cobrindo parsing, permissões e segurança em bats — `test/security.bats` · `test_helper.bash`

### paul-gauthier/aider — garimpar

- Código: 691 arquivos, 154 KB; linguagens: py 106 arq., sh 15 arq., js 7 arq., ps1 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serve como referência de implementação comprovada para o contexto de código do agente: repomap com tree-sitter (ligado a 37.18 e 34.20), formatos de edição tolerantes a falhas do LLM, watcher de arquivos e ciclo lint-corrigir. Não reutiliza código direto (Python vs Rust), mas orienta itens do F37 e do 34.22/34.20.
- Já no plano: Parcialmente: 37.18 (LSP), 34.20 (memória/contexto), 37.12/37.13 (skills e subagentes) cobrem parte; repomap com tree-sitter e formatos de edição não aparecem explicitamente no índice

✓ Gera um mapa do repositório com tree-sitter para escolher os arquivos e trechos relevantes para o contexto do LLM — `aider/repomap.py` · `RepoMap`
✓ Aplica buscas/substituições de edição do LLM de forma robusta com flex-matching sobre o código — `aider/coders/search_replace.py` · `search_replace`
✓ Observa mudanças de arquivos no repositório e oferece sugestões de inclusão no chat — `aider/watch.py` · `FileWatcher`
✓ Aplica lint e correção automática aos arquivos editados, com comandos por linguagem configuráveis — `aider/linter.py` · `Linter`
✓ Resume o histórico de conversa para caber no orçamento de tokens — `aider/history.py` · `ChatSummary`
✓ Executa comandos de shell dentro da sessão, com confirmask antes de rodar — `aider/run_cmd.py` · `run_cmd`
✗ Define múltiplos 'coders' com formatos de edição distintos (diff unificado, blocos de edição, função de arquivo inteiro) escolhidos por modelo — `aider/coders/udiff_coder.py` · `EditDiffCoder`
✗ Consulta tree-sitter com arquivos .scm por linguagem (inclui rust-tags.scm) para extrair tags de definições — `aider/queries/tree-sitter-language-pack/rust-tags.scm` · `rust-tags.scm`

### penguinmiaou/claude-channel-whatsapp — garimpar

- Código: 10 arquivos, 28 KB; linguagens: ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de gate de mensagens (pareamento com código, allowlist, expiração, limites de respostas) e a resolução LID→telefone são diretamente reaproveitáveis em crates/zylos-channels e no item 15.8 (aprovação fora do cockpit via Telegram/WhatsApp). A conversão de Markdown para formato do canal e o chunking por tamanho também servem para qualquer canal de mensagem. A ponte em si (baileys/WhatsApp) seria reimplementada em Rust, mas a lógica de controle é o valor.
- Já no plano: Parcialmente: 15.8 (aprovação fora do cockpit via canais), F27A (MCP servidor) e crates/zylos-channels cobrem a infraestrutura; o gate de pareamento/allowlist de canais de mensagem não está coberto explicitamente

✓ Servidor MCP em stdio que expõe ferramentas de canal WhatsApp via SDK oficial — `server.ts` · `StdioServerTransport`
✓ Controle de acesso com três políticas (pairing, allowlist, disabled) e códigos de pareamento expiráveis com limite de respostas e de pendentes — `server.ts` · `gate`
✓ Bloqueia envio de arquivos internos de estado (auth/access) permitindo apenas inbox — `server.ts` · `assertSendable`
✓ Resolve JIDs LID do WhatsApp de volta para números de telefone via arquivos de mapeamento recarregados a cada 30 s — `server.ts` · `loadLidMappings`
✓ Divide textos longos em mensagens do tamanho do WhatsApp, quebrando por parágrafo/linha/espaço — `server.ts` · `chunk`
✓ Converte Markdown para a formatação do WhatsApp (negrito e blocos de código) — `server.ts` · `markdownToWhatsApp`
✓ Estado de acesso gravado atomicamente (tmp + rename) com recuperação de arquivo corrompido — `server.ts` · `saveAccess`
✗ Skills de pareamento/configuração documentadas como comandos do plugin Claude — `skills/access/SKILL.md` · `SKILL.md`

### pixel-directive-llc/godot-lsp-bridge — garimpar

- Código: 26 arquivos, 62 KB; linguagens: rs 10 arq., ps1 1 arq., sh 1 arq.; licença detectada: MPL-2.0 (modelo: MPL-2.0)
- Serve ao zylos: O mecanismo de proxy stdio↔TCP com framing JSON-RPC e interceptação de métodos é referência direta para o cliente MCP stdio (27.2) e para expor LSP a agentes externos (37.18); o padrão de sintetizar respostas/diagnósticos que o servidor não provê também serve ao code mode. O código é específico de Godot, então serve como referência, não como dependência.
- Já no plano: 27.2, 37.18 (transporte stdio e inteligência via LSP)

✓ Faz proxy bidirecional entre stdin/stdout (LSP/JSON-RPC com framing Content-Length) e o Language Server do Godot via TCP, para uso pelo Claude Code — `src/main.rs` · `Cli`
✓ Intercepta mensagens do cliente e sintetiza respostas localmente (workspace/symbol, callHierarchy), marcando sub-pedidos com IDs prefixados — `src/bridge.rs` · `handle_client_message`
✓ Descoberta automática de instâncias do Godot sondando portas 6005-6014 com backoff exponencial e reconnect em troca de projeto — `src/discovery.rs` · `connect_with_backoff`
✓ Framing LSP próprio com Content-Length, limite de 64 MiB por mensagem e testes de round-trip e mensagens malformadas — `src/framing.rs` · `read_message`
✓ Gera diagnósticos LSP para arquivos .gdshader rodando Godot headless com script embutido, parseando stderr, com debounce e cancelamento de tarefas em voo — `src/shader.rs` · `validate_shader`
✓ Subcomandos update (auto-atualização do binário via release do GitHub) e doctor (diagnóstico de PATH e conectividade LSP com código de saída legível por máquina) — `src/doctor.rs` · `run`
✓ Configuração persistente por plataforma (APPDATA/Library/.config) em JSON, com resolução flag CLI → arquivo → padrão — `src/config.rs` · `Config`

### promptromp/python-remote-debug-skill — garimpar

- Código: 13 arquivos, 4 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os scripts são referência direta para uma skill de diagnóstico do zylos (ex.: `zylos-cli doutor` ou item 34.5 de investigação de CI) quando precisar obter stack traces de processos Python vivos, inclusive workers gevent. Como o zylos é Rust, valeria portar a técnica (remote exec + dump de frames) ou usá-la como skill externa para depurar subprocessos Python; utilidade real, porém marginal.
- Já no plano: parcial: 34.5 (investigador de CI/playbook) e 17.8 (diagnóstico `zylos-cli doutor`) cobrem diagnóstico, mas nenhum item cobre dump de stack remoto de processos Python

✓ Enumera frames de todas as threads do SO com sys._current_frames() e threading.enumerate(), gravando os stack traces em /tmp/debug_threads_<PID>.txt — `skills/debug-remote/scripts/debug_threads.py` · `frames`
✓ Encontra todos os Greenlet via gc.get_objects() com isinstance(obj, gevent.Greenlet), pois sys._current_frames() não mostra greenlets — `skills/debug-remote/scripts/debug_gevent.py` · `greenlets`
✓ Inspeciona também greenlets crus (hub) e extrai o stack de cada um pelo atributo gr_frame com traceback.format_stack — `skills/debug-remote/scripts/debug_gevent.py` · `raw_greenlets`
✓ Reporta estado vivo de cada greenlet: g.dead, g.started e g.ready() — `skills/debug-remote/scripts/debug_gevent.py` · `g.dead`
✓ Mecanismo de injeção é o sys.remote_exec do Python 3.14 executado como root no processo alvo, com saída em arquivo porque stdout não está disponível no processo remoto — `skills/debug-remote/scripts/debug_gevent.py` · `sys.remote_exec`
✓ Depura coleta de lixo sem dependências além de gevent/greenlet no processo alvo; trata ImportError graciosamente — `skills/debug-remote/scripts/debug_gevent.py` · `ImportError`
✗ Empacotado como plugin/skill do Claude (marketplace.json e plugin.json) com CI e pre-commit — `.claude-plugin/marketplace.json` · `marketplace.json`

### officecli/officecli — descartar

- Código: 82 arquivos, 38 KB; linguagens: sh 18 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Os scripts apenas clonam a pasta de skills e copiam para ~/.codex/skills ou ~/.openclaw/skills, sem implementar nenhuma lógica de geração de documentos — `scripts/install-skill.sh` · `install_skill`
✓ O binário officecli não está no repo; é baixado por curl de outro repositório (officecli/officecli-dist) em tempo de instalação — `skills/officecli/env-common.sh` · `install_officecli_binary`
✓ A verificação de ambiente só testa se o binário responde a comandos e procura literais de texto na saída de 'config status' e 'whoami' — `skills/officecli/check-officecli-env.sh` · `check_generation_ready`
✓ O 'fix' configura o serviço externo alimentando URLs e chaves de API via stdin no binário, ligando o produto a um SaaS pago (platform.officecli.io) — `skills/officecli/fix-officecli-env.sh` · `run_set_license`
✓ A desinstalação se resume a apagar o binário baixado — `skills/officecli/uninstall-officecli.sh` · `uninstall_officecli_binary`
✓ A variante para OpenClaw lê caminho do binário e comando de ponte de um config.yaml via sed, sem código de integração real — `skills/openclaw-officecli/check-officecli-env.sh` · `officecli_path_override`
✓ Os 'demos' são artefatos binários (docx/pptx/xlsx) e previews, não código; o fluxo 'agente' mencionado é só texto de instruções — `scripts/install-openclaw-skill.sh` · `install_binary_via_dist`

### oh-da/dataink — descartar

- Código: 48 arquivos, 14 KB; linguagens: py 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Verificador de razão de contraste WCAG 2.x (AA normal, texto grande, marcas não-textuais) que recebe duas cores hex na linha de comando — `scripts/check_contrast.py` · `contrast_ratio`
✓ Checa distinguibilidade de paletas por delta-E CIE76 sob visão normal e simulação de protanopia/deuteranopia/tritanopia com matrizes de Machado 2009 — `scripts/check_palette.py` · `CVD_MATRICES`
✓ Detecta texto hebraico/árabe (RTL) e dá instruções de tratamento por versão do matplotlib, mantendo a geometria do gráfico LTR — `scripts/check_rtl.py` · `count_rtl`
✓ Hook PostToolUse do Claude Code que detecta escrita de arquivo que gera gráfico e sugere rodar o skill visualization-review uma vez por sessão via arquivo de estado em tempdir — `scripts/viz-file-detector.py` · `already_nudged`
✓ Skills são conteúdo em Markdown com referências (tipos de gráfico, layout de dashboard, regras de revisão), não código executável — `skills/visualization-review/SKILL.md` · `visualization-review`
✓ Teste próprio que roda os scripts de checagem — `tests/run_checks.py` · `run_checks`

### ojusave/eventsubscriptionplayground — descartar

- Código: 13 arquivos, 17 KB; linguagens: js 8 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: 21.2 (webhook ligado ao executor), 34.12 (gatilhos por webhook em .zylos/gatilhos.toml), F21/F28B

✓ Servidor Express que cria endpoints de webhook com ID aleatório e os serve via ngrok — `routes/webhookRoutes.js` · `webhookRoutes`
✓ Validação de endpoint do Zoom calculando HMAC-SHA256 do plainToken com o secretToken — `routes/webhookRoutes.js` · `handleWebhook`
✓ Conexão WebSocket ao Zoom (wss://ws.zoom.us) com heartbeat a cada 30 s — `routes/webhookRoutes.js` · `handleWebSocketConnection`
✓ Vários modos de autenticação de webhook: sem header, token JWT emitido localmente, Basic e header customizado — `utils/utils.js` · `webhookOAuth`
✓ Cache em memória simples (objeto aninhado) usado para guardar configurações de endpoint — `services/cache.js` · `Cache`
✓ Cliente Redis que limpa o banco (flushdb) ao iniciar o servidor, mas o código comentado mostra que foi substituído pelo cache em memória — `services/redis.js` · `clearRedisCache`
✓ Socket.io emite eventos recebidos por sala (endpointId) para visualização em página HTML — `services/socketio.js` · `io`
✓ Sessão Express com segredo fixo 'secret' e cookie inseguro, hardcoded em código — `middleware/middleware.js` · `module.exports`

### omacatl94/smart-compact — descartar

- Código: 6 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — o zylos já planeja sessões portáteis, retomada de contexto e compactação (37.5, 37.6, 37.21, 34.20) com muito mais robustez; aqui há apenas um hook shell que injeta uma string no Claude Code.
- Já no plano: 37.5, 37.6, 37.21, 34.20

✓ Script shell que verifica se existe arquivo de contexto da sessão anterior para o diretório atual, sem ler o conteúdo — `scripts/smart-compact-check.sh` · `PROJECT_PATH`
✓ Deriva o caminho do projeto convertendo '/' e espaços em '-', seguindo a convenção do Claude Code — `scripts/smart-compact-check.sh` · `CONTEXT_FILE`
✓ Calcula tamanho e data de modificação do arquivo de contexto com stat multiplataforma (macOS/Linux) — `scripts/smart-compact-check.sh` · `MOD_DATE`
✓ Emite JSON de saída de hook SessionStart com additionalContext que instrui o agente a perguntar se quer carregar o contexto salvo — `scripts/smart-compact-check.sh` · `hookSpecificOutput`
✓ Contexto salvo em ~/.claude/projects/<projeto>/smart-compact-context.md, fora do repositório — `scripts/smart-compact-check.sh` · `CONTEXT_FILE`
✗ Configuração de hooks do plugin Claude Code registrando o script como hook de sessão — `hooks/hooks.json` · `hooks.json`

### omrajguru05/hig-compliance-auditor — descartar

- Código: 10 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ install.sh apenas cria ~/.claude/skills/hig-compliance-auditor e baixa arquivos Markdown por curl do GitHub raw — `install.sh` · `SKILL_DIR`
✓ Instalação para o Claude Code, sem código executável além do script shell (1 arquivo sh, ~1 KB no total) — `install.sh` · `set -e`
✓ Nenhum arquivo Rust, Python ou outro código-fonte real na árvore: 10 arquivos, sendo 1 sh e o resto docs/licença/instalador — `README.md` · `SKILL.md`
✗ Conteúdo é documentação de auditoria de conformidade Apple HIG (fundamentos, checklists, adaptação web/PWA), sem lógica implementada — `skills/hig-compliance-auditor/references/compliance-checklists.md` · `SKILL.md`
✗ Empacotado como plugin do Claude (.claude-plugin/plugin.json) e arquivo .skill, não como biblioteca ou ferramenta de código — `.claude-plugin/plugin.json` · `plugin.json`

### oopsyz/linkedin-scam-detector — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem bytes de código em nenhuma linguagem; nenhum arquivo fonte — `README.md` · `LinkedIn.md`
✗ Conteúdo empacotado como plugin do Claude (skill em markdown), não como biblioteca ou ferramenta — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill definida apenas por documento de instruções — `skills/linkedin-scam-detector/SKILL.md` · `SKILL.md`
✗ Licença MIT declarada — `LICENSE` · `LICENSE`
✗ Não há implementação de detecção de golpes, análise de mensagens ou chamadas de API em código — `LinkedIn.md` · `POST.md`

### openai/openai-openapi — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código-fonte; a árvore inteira são docs, metadados e a especificação da API — `README.md` · `openai-openapi`
✓ A única arte real é a especificação OpenAPI da API da OpenAI em formato YAML — `openapi.yaml` · `openapi`
✓ Mesma especificação duplicada em formato JSON — `openapi.json` · `openapi`
✓ CI existe apenas para validar arquivos gerados, não para construir software — `.github/workflows/generated-files.yml` · `generated-files`
✗ Guia de contribuição para manter a especificação, não implementação — `CONTRIBUTING.md` · `CONTRIBUTING`
✗ Política de segurança do repositório de especificação — `SECURITY.md` · `SECURITY`
✗ Arquivo de instruções para agentes sobre manutenção da especificação, sem lógica de programa — `AGENTS.md` · `AGENTS`

### openclaw/slacrawl — descartar

- Código: 352 arquivos, 48 KB; linguagens: go 114 arq., sh 4 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Coleta paginada do histórico do Slack com janela since/until, limite de 500 mudanças por página e retomada por cursor durável do servidor — `internal/acquisition/collect.go` · `Collect`
✓ Cliente de aquisição valida origem HTTPS (HTTP só em loopback), token sem espaços e limita tamanho de resposta com LimitReader — `internal/acquisition/client.go` · `NewClient`
✓ Relatórios de digest, canais silenciosos e tendências semanais (teto de 520 semanas) lidos de uma store SQLite local — `internal/cli/analytics.go` · `runAnalyticsTrends`
✓ Projeto é ferramenta de crawl/arquivamento do Slack, não agente: não há gateway de modelos, memória/RAG, sandbox de código nem orquestração de agentes em nenhum trecho — `cmd/slacrawl/main.go` · `main`
✗ CLI em Go com ~25 subcomandos (sync, import, purge, tail, watch, sql) roteados por App.Run com formatos text/json/log — `internal/cli/app.go` · `App.Run`
✗ Commit de página com recibo verificado por SHA-256 e checagem de revision/sequence monotônicos antes de aceitar — `internal/acquisition/client.go` · `Client.Commit`
✗ Política de admissão de canais que classifica IM/MPIM/canais públicos e privados a partir de flags nativas do Slack, com exclusão de DM prevalecendo — `internal/admission/policy.go` · `NativeFlags.Kind`

### opentriangle/opentriangle-plugin — descartar

- Código: 8 arquivos, 7 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F27 (27.1-27.5, 27.16) já cobre servidor MCP e integração de ferramentas; nada aqui acrescenta

✓ Servidor MCP definido com FastMCP, expondo ferramentas para buscar empresas, ver categorias e detalhes via API externa — `servers/opentriangle_mcp.py` · `mcp = FastMCP("opentriangle")`
✓ Ferramenta de busca de empresas por nome, categoria, cidade, CEP ou coordenadas com raio e limite — `servers/opentriangle_mcp.py` · `search_businesses`
✓ Ferramenta que consulta horários disponíveis filtrando por status AVAILABLE e intervalo de datas — `servers/opentriangle_mcp.py` · `get_available_slots`
✓ Ferramenta autenticada por token de ambiente que reserva um horário via POST — `servers/opentriangle_mcp.py` · `book_appointment`
✓ Ferramentas autenticadas para listar e cancelar agendamentos próprios — `servers/opentriangle_mcp.py` · `cancel_appointment`
✓ Requisições HTTP feitas com httpx.AsyncClient e cabeçalho Bearer opcional — `servers/opentriangle_mcp.py` · `_headers`
✗ Empacotado como plugin do Claude com manifesto, MCP config e um skill em Markdown; nenhum código além do servidor — `.claude-plugin/plugin.json` · `plugin.json`

### openzeppelin/cairo-contracts — descartar

- Código: 776 arquivos, 33 KB; linguagens: rs 21 arq., py 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pacote de macros procedurais em Rust que gera constantes de hash de tipo SNIP-12 para structs Cairo — `packages/macros/src/attribute/type_hash/definition.rs` · `type_hash`
✓ Contratos de controle de acesso (AccessControl e Ownable) em Cairo — `packages/access/src/accesscontrol/accesscontrol.cairo` · `AccessControl`
✓ Implementação de conta multifirmação em Cairo — `packages/account/src/multisig_account/multisig_account.cairo` · `MultisigAccount`
✓ Governança on-chain com votação, quórum e timelock em Cairo — `packages/governance/src/timelock/timelock_controller.cairo` · `TimelockController`
✓ Biblioteca de assinatura pós-quântica Falcon-512 embutida no pacote de contas — `packages/account/src/falcon_512/verifier.cairo` · `Falcon512`
✓ Script utilitário que roda `scarb build` e `starkli class-hash` para gerar constantes de class hash dos presets — `scripts/generate_class_hashes.py` · `compute_class_hash`
✓ Parser leve de argumentos de atributos para macros, cuidando de strings, tuplas e genéricos — `packages/macros/src/attribute/common/args.rs` · `split_top_level_args`

### orinachum/onboarding-claude-code — descartar

- Código: 89 arquivos, 23 KB; linguagens: sh 10 arq., rb 1 arq., js 1 arq.; licença detectada: LICENSE: Creative Commons Attribution 4.0 International License (CC BY 4.0)  (modelo: CC BY 4.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Worker do Cloudflare Pages faz content negotiation para servir gêmeos markdown de páginas HTML a agentes — `_worker.js` · `markdownTwin`
✓ Plugin Jekyll gera gêmeos .md de cada página e um llms-full.txt concatenado no build — `_plugins/llm_markdown.rb` · `MarkdownTwinGenerator`
✓ Hook UserPromptSubmit contabiliza uso de slash commands em JSON com lock flock para modo jogo — `hooks/scripts/track-prompt.sh` · `SLASH_CMD`
✓ Hook Stop rastreia tokens e sugere recursos não usados com níveis por número de Fibonacci — `hooks/scripts/track-stop.sh` · `is_fibonacci`
✓ Script de migração leve de esquema que restaura game-data.json de versões antigas do plugin em cache — `hooks/scripts/migrate-data.sh` · `EXPECTED`
✓ Scripts bash que consultam a API do GitHub via gh para buscar comentários de review de PR — `agents/scripts/fetch-pr-comments.sh` · `PR`
✓ Script que responde a comentário de PR e resolve a thread via mutation GraphQL — `agents/scripts/reply-and-resolve.sh` · `THREAD_ID`
✓ Script que faz polling esperando Copilot e Qodo revisarem um PR antes de prosseguir — `agents/scripts/wait-for-reviews.sh` · `HAS_COPILOT`

### ornelaseduardo/doom — descartar

- Código: 884 arquivos, 6 KB; linguagens: ts 231 arq., tsx 152 arq., mjs 13 arq., js 2 arq., cjs 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca de componentes React exportada como pacote (doom-design-system), com dezenas de componentes de UI — `index.ts` · `DesignSystemProvider`
✓ Renderizador A2UI para exibir UI gerada por LLMs, com catálogo de componentes para consumo por modelo — `components/A2UI/index.ts` · `componentCatalog`
✓ Camada de filtro headless pura (AST) separada da UI, com avaliador de condições — `lib/filter/ast/index.ts` · `evaluateFilter`
✓ Builder de filtros com conversão entre rascunho e AST — `lib/filter/index.ts` · `FilterBuilder`
✓ Motor de gráficos com renderização WebGPU dentro do componente Chart (muitos arquivos, mas é UI de dataviz) — `components/A2UI/index.ts` · `Renderer`
✓ Projeto configurado como Storybook Next.js, não como CLI nem serviço — `.storybook/main.ts` · `StorybookConfig`

### pablokohan30-ux/biocharpro-claude-plugin — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório é um plugin do Claude composto só por manifestos e documentação, sem nenhum arquivo de código (bytes de código: nenhuma) — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração de servidor MCP apenas como entrada de JSON, sem implementação cliente ou servidor — `.mcp.json` · `.mcp.json`
✗ Skills são definidas só como instruções em Markdown, sem lógica executável — `skills/simulate-biochar/SKILL.md` · `SKILL.md`
✗ Domínio de nicho agro/biochar (comparar feedstocks, extrair análise laboratorial, simular biochar), sem relação com gateway de modelos, daemon, sandbox ou RAG — `README.md` · `README.md`
✗ Licença MIT presente, mas cobrindo apenas conteúdo documental — `LICENSE` · `LICENSE`
✗ Documento de privacidade sem qualquer código associado que trate dados — `PRIVACY.md` · `PRIVACY.md`

### pallets/click — descartar

- Código: 179 arquivos, 241 KB; linguagens: py 17 arq., sh 1 arq.; licença detectada: LICENSE.txt: Copyright 2014 Pallets  (modelo: BSD-3-Clause (Copyright 2014 Pallets, LICENSE.txt))
- Serve ao zylos: Nada diretamente: é código Python, e o zylos já tem CLI (zylos-cli) e itens 37.11/13.x cobrindo ergonomia de linha de comando. No máximo inspiração conceitual para help/formatação, sem valor de código.
- Já no plano: não (CLI própria em 13.x/27.2/37.11; nada depende de frameworks externos de CLI)

✓ Framework de CLI baseado em decoradores que converte funções em objetos Command com parâmetros anexados — `src/click/decorators.py` · `command`
✓ Contexto de invocação que carrega estado por nível (parent, default_map, resilient_parsing) e funciona como context manager — `src/click/core.py` · `Context`
✓ Parser de opções/argumentos interno com tratamento de flags que precisam de valor via sentinel — `src/click/parser.py` · `_OptionParser`
✓ Barra de progresso em terminal com ETA, largura automática e renderização diferida por TTY — `src/click/_termui_impl.py` · `ProgressBar`
✓ Suporte específico a console do Windows via ctypes/ReadConsoleW/WriteConsoleW em UTF-16-LE — `src/click/_winconsole.py` · `_WindowsConsoleReader`
✓ Compatibilidade de streams com detecção de encoding e correção de streams mal configurados — `src/click/_compat.py` · `_force_correct_text_stream`
✓ Wrapper de texto que mede largura ignorando sequências ANSI ao formatar help — `src/click/_textwrap.py` · `TextWrapper`
✓ Suporte de autocompletar de shell (CompletionItem) integrado ao Group — `src/click/shell_completion.py` · `CompletionItem`

### pallets/jinja — descartar

- Código: 107 arquivos, 132 KB; linguagens: py 26 arq., sh 1 arq.; licença detectada: LICENSE.txt: Copyright 2007 Pallets  (modelo: BSD-3-Clause (Copyright 2007 Pallets, LICENSE.txt))
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de templates em Python puro que compila templates para código Python — `src/jinja2/__init__.py` · `Environment`
✓ Compilador que gera código Python a partir da árvore de nós do template — `src/jinja2/compiler.py` · `CodeGenerator`
✓ Runtime de contexto imutável com resolução de variáveis e blocos — `src/jinja2/runtime.py` · `Context`
✓ Cache de bytecode de templates em filesystem ou memcached com checksum de invalidação — `src/jinja2/bccache.py` · `BytecodeCache`
✓ Ambiente sandboxed que intercepta operações para execução segura de templates — `docs/sandbox.rst` · `sandboxed`
✓ Reescrita de tracebacks para apontar ao código do template em vez do compilado — `src/jinja2/debug.py` · `rewrite_traceback_stack`
✓ Geração do padrão de identificadores Unicode por script — `scripts/generate_identifier_pattern.py` · `pattern`

### patchline-ai/aria — descartar

- Código: 30 arquivos, 45 KB; linguagens: ts 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: o repositório é um pacote de prompts/skills para o ecossistema Claude com validadores próprios, não código de agente. A única ideia tangencial é o smoke-test que valida skills contra o tools/list de um servidor MCP, mas o zylos já cobre cliente MCP e skills no plano.
- Já no plano: 37.12 e 37.16 (skills e cliente MCP completo), 32.9/35.4 (integridade de skills/plugins)

✓ Define a lista dos skills 'moment' (drop, link, fans, operator) e valida que cada pasta tem SKILL.md com frontmatter cujo name confere — `scripts/smoke-test.ts` · `MOMENT_SKILLS`
✓ Aponta para um endpoint MCP remoto hospedado (SaaS), com override por variável de ambiente PATCHLINE_MCP_URL — `scripts/smoke-test.ts` · `DEFAULT_MCP_URL`
✓ Faz handshake JSON-RPC MCP (initialize → initialized → tools/list) capturando mcp-session-id do transporte Streamable HTTP — `scripts/smoke-test.ts` · `listServerTools`
✓ Valida metadados RFC 9728 de recurso protegido OAuth do servidor MCP (resource e authorization_servers) — `scripts/smoke-test.ts` · `checkProtectedResourceMetadata`
✓ Valida esquema de plugin.json, marketplace.json e .mcp.json (entrada com url+type ou command) — `scripts/validate.ts` · `checkMcpJson`
✓ Impõe seções obrigatórias nos skills (Your task, Step/Rule N, Common mistakes) e lista conservadora de IDs de modelo Claude — `scripts/validate.ts` · `REQUIRED_SECTIONS`
✓ Cruza referências mcp__aria__* em frontmatter e corpo dos skills contra o tools/list real do servidor — `scripts/smoke-test.ts` · `collectReferencedTools`

### petarstoev02/shipnote — descartar

- Código: 15 arquivos, 4 KB; linguagens: sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Publica texto no Threads em duas etapas: cria um contêiner de mídia e depois publica via threads_publish da Meta Graph API — `scripts/post-threads.sh` · `CREATE_RESPONSE`
✓ Deleta um post do Threads chamando DELETE no graph.threads.net e checando "success":true com grep — `scripts/delete-threads.sh` · `RESPONSE`
✓ Lista posts recentes do Threads com campos id, text, timestamp e permalink — `scripts/list-threads.sh` · `ERROR`
✓ Varre diretórios de repositórios git buscando commits desde um timestamp, com contagem de commits e arquivos alterados — `scripts/scan-repos.sh` · `REPOS_PATH`
✗ O projeto é distribuído como plugin de marketplace do Claude, não como crate ou binário — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skills do projeto (setup, schedule, log, generate-post) são apenas documentação em Markdown, sem código executável Rust ou shell além dos scripts — `skills/shipnote/SKILL.md` · `SKILL.md`

### petro-nazarenko/mobile-skills — descartar

- Código: 21 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada: é conteúdo estático de skills para Claude Code em React Native, sem mecanismo, código ou licença aproveitáveis pelo zylos.
- Já no plano: não

✓ O script de teste é um shell script simples, não um projeto compilável — `tests/run_tests.sh` · `run_tests.sh`
✗ Nenhum arquivo de código foi encontrado no repositório (0 bytes de código, linguagens: nenhuma); o resumo lista 21 arquivos só de documentação e dados — `README.md` · `nenhum (não há trecho de código)`
✗ O repositório é um plugin de marketplace para Claude, definido por JSON de manifesto, não por código — `.claude-plugin/plugin.json` · `plugin.json`
✗ O conteúdo principal é uma skill de melhores práticas React Native em Markdown, com referências temáticas (Expo, FlatList, Metro, navegação, código por plataforma) — `skills/react-native-best-practices/SKILL.md` · `SKILL.md`
✗ Há um diretório de testes com avaliações em JSON e um script shell, sem código Rust ou de outra linguagem — `tests/evals.json` · `evals.json`
✗ Sem arquivo de licença, então reuso não é permitido por padrão — `README.md` · `nenhum`

### phamvuhoang/muapi-marketing-video-plugin — descartar

- Código: 12 arquivos, 33 KB; linguagens: ts 1 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Praticamente nada: o zylos já cobre servidor MCP completo (27A) e ferramentas HTTP/OpenAPI (28.7-28.9); a sondagem assíncrona e o upload multipart são triviais. No máximo, é mais um provedor de mídia que poderia entrar via OpenAPI/Composio sem código novo.
- Já no plano: 27.1-27.5 (servidor MCP), 28.7-28.9 (ferramenta HTTP, OpenAPI, Composio)

✓ Servidor MCP via SDK oficial com transporte stdio, expondo ~10 ferramentas de mídia generativa — `mcp-server/src/index.ts` · `StdioServerTransport`
✓ Ferramenta de geração de imagem texto→imagem (Flux Dev/Midjourney) com esquema de entrada JSON — `mcp-server/src/index.ts` · `muapi_generate_image`
✓ Ferramenta que anima imagem estática em vídeo com seleção de modelo (kling-pro, minimax-pro, runway-gen3) — `mcp-server/src/index.ts` · `muapi_image_to_video`
✓ Sondagem de tarefas assíncronas em laço com timeout e intervalo fixos (5 min / 3 s) — `mcp-server/src/index.ts` · `pollUntilDone`
✓ Upload multipart de arquivo local para URL de CDN, com mapeamento manual de MIME types — `mcp-server/src/index.ts` · `muapiUploadFile`
✓ Cliente HTTP próprio com chave de API em cabeçalho x-api-key lida de variável de ambiente — `mcp-server/src/index.ts` · `muapiPost`
✓ Script de setup em bash que instala dependências, compila e gera trecho de configuração para Claude Desktop/CLI — `scripts/setup.sh` · `CONFIG_SNIPPET`
✗ Empacotado como plugin Claude com hooks e skill de marketing de vídeo (só documentação na skill) — `skills/muapi-video-marketing/SKILL.md` · `SKILL.md`

### phosphor-icons/core — descartar

- Código: 18163 arquivos, 501 KB; linguagens: ts 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é essencialmente um acervo de milhares de ícones SVG organizados por peso (thin, light, regular, bold, fill, duotone), sem lógica de aplicação. — `assets/bold/arrow-up-bold.svg` · `svg`
✓ Script que ingere ícones de uma API externa (api.phosphoricons.com) e gera um catálogo TypeScript com nome, categorias, tags e codepoint. — `scripts/catalog.ts` · `pascalize`
✓ Verificador de assets que valida viewBox, uso de currentColor, codepoints na faixa de uso privado (PUA) e categorias dos ícones. — `scripts/verify.ts` · `assertValidAssets`
✓ Script de preparação que move SVGs de uma pasta bruta, inferindo o peso pelo sufixo do nome do arquivo e injetando fill="currentColor". — `scripts/collate.ts` · `getWeightFromFilename`
✓ Definição dos estilos e categorias de ícones via enums TypeScript, mais a interface de metadados de cada entrada do catálogo. — `src/types.ts` · `IconEntry`
✓ Constantes de caminho e versionamento numérico usadas pelos scripts internos. — `scripts/index.ts` · `ASSETS_PATH`
✓ Configuração de build como biblioteca web (Vite), não como ferramenta CLI relevante. — `vite.config.ts` · `defineConfig`

### phosphor-icons/react — descartar

- Código: 4572 arquivos, 86 KB; linguagens: tsx 4538 arq., ts 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Arquivo barril gerado que reexporta ~450 componentes de ícones e o contexto IconContext — `src/index.ts` · `IconContext`
✓ Componente de ícone com forwardRef que repassa pesos SVG ao IconBase — `src/csr/Engine.tsx` · `EngineIcon`
✓ Definições de pesos (bold, duotone, fill, light, regular, thin) como mapa de elementos SVG — `src/defs/Engine.tsx` · `IconWeight`
✓ Variante SSR que usa SSRBase em vez de IconBase para render no servidor — `src/ssr/Engine.tsx` · `SSRBase`
✓ Todos os arquivos de ícone são marcados como gerados, sem lógica além de render de SVG — `src/csr/Graph.tsx` · `GraphIcon`
✓ Exemplo de uso da biblioteca, não funcionalidade de produto — `example/CustomIcon.tsx` · `CustomIcon`
✗ Scripts de montagem/geração do pacote em TypeScript — `scripts/assemble.ts` · `assemble`

### pierre-louis242/dep-env-awareness — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem nenhum byte de código: seção de linguagens reporta 'nenhuma' e não há arquivo-fonte na árvore — `README.md` · `dep-env-awareness`
✓ Único conteúdo funcional é um arquivo Markdown de skill, não implementação — `skills/dep-env-check/SKILL.md` · `dep-env-check`
✓ Licença MIT presente, mas protege apenas documentação — `LICENSE` · `MIT`
✗ Empacotado como plugin do Claude Code, não como biblioteca ou ferramenta Rust — `.claude-plugin/plugin.json` · `plugin`

### piyushgarg-dev/tally-erp-skill — descartar

- Código: 96 arquivos, 16 KB; linguagens: go 25 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (skills são cobertas pelo 37.12 e o F38 já rastreia mattpocock/skills e obra/superpowers; este repo é um skill de domínio ERP, não um mecanismo)

✓ CLI read-only para o gateway XML do TallyPrime com subcomandos ping, companies, object, collection, report, raw, template, sync e query — `cmd/tally/main.go` · `usage`
✓ Monta e envia envelopes XML via HTTP POST para o host/porta do Tally, com timeout configurável — `internal/cli/companies.go` · `runCompaniesWithIO`
✓ Construção de requisições de coleção TDL com campos, filtro por grupo pai e expressão de filtro — `internal/cli/collection.go` · `BuildCollectionTDL`
✓ Sincroniza dados do Tally para cache em árvore de arquivos particionada (all.csv, by-party, by-stock, by-month) e escreve índice JSON — `internal/cache/writer.go` · `WriteCache`
✓ Consulta local do cache por party/stock com glob e por faixa de datas, filtrando em memória — `internal/cache/reader.go` · `Query`
✓ Sanitiza nomes de party/stock para nomes de arquivo seguros (trim, substituições, limite de 100 caracteres) — `internal/cache/sanitize.go` · `SanitizeFilename`
✓ Índice de metadados do cache (empresa, período, total de linhas, listas de parties/stock/meses) em index.json — `internal/cache/index.go` · `WriteIndex`
✓ Distribuído como skill do Claude Code com binários pré-compilados para darwin/linux/windows e templates XML de relatórios — `skills/tally-erp/SKILL.md` · `SKILL`

### planetscale/claude-plugin — descartar

- Código: 81 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Quase nada em código: a ideia de manifesto de procedência de skills (repo/ref/SHA) ecoa itens já cobertos, e as skills em Markdown são conteúdo de banco de dados específico do PlanetScale, não mecanismo.
- Já no plano: não (parcialmente relacionado a 32.9 e 35.4, que já cobrem integridade/procedência de skills e plugins, e a 37.12 de skills; o que sobra não é coberto nem necessário)

✓ Script bash que clona dois repositórios upstream com depth 1 e copia o conteúdo para dentro do checkout (vendoring sem submódulos) — `scripts/sync-skills.sh` · `DATABASE_SKILLS_REPO`
✓ Grava um manifesto de procedência com repositório, ref e SHA de cada fonte vendida — `scripts/sync-skills.sh` · `SKILLS_SHA`
✓ Limpa e recopia o diretório database-skills inteiro a cada sincronização — `scripts/sync-skills.sh` · `DATABASE_SKILLS_SHA`
✓ Restaura o conteúdo do repositório planetscale/skills via tar, excluindo .git — `scripts/sync-skills.sh` · `planetscale-skills`
✓ Há workflow de CI apenas para re-sincronizar as skills vendidas, sem código próprio testado — `.github/workflows/update-skills.yml` · `update-skills`
✗ Todo o restante do repositório são arquivos Markdown de skills (MySQL, Postgres, Vitess, PlanetScale) e metadados de plugin; só 1 arquivo sh de código em todo o repo (81 arquivos) — `planetscale-skills/00-safe-orchestrator/SKILL.md` · `00-safe-orchestrator`

### playbooktv/rayden-ui-design-skill — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. O repositório não contém código que possa ser assimilado; no máximo material de referência para docs de design do cockpit (F23), o que o plano já cobre por conta própria.
- Já no plano: não

✓ Árvore contém 13 arquivos, todos .md, .json (manifesto de plugin) e LICENSE; nenhuma linguagem de código detectada (bytes de código: nenhuma). — `README.md` · `Rayden`
✓ Skills 'rayden-code' e 'rayden-use' são material de instrução (regras de design, anti-padrões, tokens), não implementação executável. — `skills/rayden-code/RAYDEN_RULES.md` · `RAYDEN_RULES.md`
✓ Resumo indica tamanho 0 KB de código e nenhum trecho de código central retornado, confirmando ausência de mecanismo reaproveitável. — `README.md` · `Rayden`
✗ Não há código-fonte em nenhuma pasta; a raiz de skills traz apenas SKILL.md e um manifesto .claude-plugin/plugin.json. — `skills/rayden-use/SKILL.md` · `SKILL.md`
✗ Há uma pasta de submissão duplicando as skills (antigravity-submission), reforçando o caráter documental/tutorial. — `antigravity-submission/rayden-code/SKILL.md` · `SKILL.md`

### polyfill-rs/is_terminal_polyfill — descartar

- Código: 22 arquivos, 2 KB; linguagens: rs 1 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (arquivos LICENSE-APACHE e LICENSE-MIT; o resumo marcou 'sem arquivo de licença' por procurar um único LICENSE))
- Serve ao zylos: nada
- Já no plano: não

✓ Define uma trait selada `IsTerminal` com o método `is_terminal`, que apenas delega para `std::io::IsTerminal` da própria std — `src/lib.rs` · `IsTerminal`
✓ Implementa a trait para File, Stdin, Stdout, Stderr e seus locks via macro — `src/lib.rs` · `impl_is_terminal`
✓ No Windows usa heurística de nome de dispositivo (msys-/cygwin-...-pty) herdada da std, sem código próprio — `src/lib.rs` · `is_terminal`
✓ Não há nenhum outro arquivo Rust: só configuração de CI, renovate e docs (22 arquivos, 1 .rs) — `Cargo.toml` · `Cargo.toml`

### polymarket/py-clob-client — descartar

- Código: 111 arquivos, 47 KB; linguagens: py 26 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente HTTP do CLOB com três níveis de autenticação (L0 público, L1 chave privada, L2 credenciais de API) e cache local de tick size com TTL — `py_clob_client/client.py` · `ClobClient`
✓ Construção e assinatura de ordens via EIP-712 com Signer e OrderBuilder — `py_clob_client/order_builder/builder.py` · `OrderBuilder`
✓ Autenticação L2 por HMAC nas requisições autenticadas — `py_clob_client/signing/hmac.py` · `hmac`
✓ Assinatura EIP-712 com estrutura de mensagem tipada — `py_clob_client/signing/eip712.py` · `eip712`
✓ Cliente separado para fluxos RFQ (request/quote/accept/approve) pendurado no cliente principal — `py_clob_client/rfq/rfq_client.py` · `RfqClient`
✓ Tipos de dados do domínio de trading (ordens, book, scoring) como dataclasses — `py_clob_client/clob_types.py` · `OrderArgs`
✓ Configuração fixa de contratos por chain (Polygon 137 e Amoy 80002), incluindo variante neg_risk — `py_clob_client/config.py` · `get_contract_config`
✓ Exceções de API com status code e mensagem extraída da resposta httpx — `py_clob_client/exceptions.py` · `PolyApiException`

### posthog/ai-plugin — descartar

- Código: 62 arquivos, 35 KB; linguagens: py 12 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de código reaproveitável: é bash/Python acoplado aos hooks do Claude Code/Codex e à nuvem do PostHog, antagônico ao zylos local-first. As ideias de gate fail-closed de escrita e lista de ferramentas somente leitura já têm equivalentes próprios no plano.
- Já no plano: F14 (14.2 Perfil da ferramenta, 14.3 egress, 14.7 detector), F15 (aprovação e regras), 37.3 (ganchos do laço do agente) e 35.1 (recibos de execução) já cobrem gating, aprovação por ferramenta e rastro de sessão

✓ Portão PreToolUse em bash que devolve permissionDecision 'ask' para chamadas de escrita no MCP do PostHog, com variáveis DISABLE/DENY/ALLOW por glob — `hooks/gate-exec-write.sh` · `ask`
✓ Hook PermissionRequest do Codex que só aprova leituras conhecidas em modo --fail-closed e sai sem veredito em qualquer falha, deixando o Codex perguntar — `hooks/codex-gate-exec-write.sh` · `gate`
✓ Gerador que extrai do registry do PostHog as ferramentas com readOnlyHint=true e grava hooks/read-tools.txt, recusando escrever a lista se vazia — `scripts/generate-read-tools.sh` · `REGISTRY_BASE_URL`
✓ Validador JSON escrito em bash puro (limites de tamanho, profundidade e peças) que só libera quando permission_mode é exatamente bypassPermissions no nível superior — `hooks/gate-exec-write.sh` · `bash_top_level_bypass`
✓ Hook SessionEnd que parseia o JSONL da sessão e envia eventos $ai_generation/$ai_span/$ai_trace para o PostHog, sem efeito se POSTHOG_LLMA_CC_ENABLED/POSTHOG_API_KEY não estiverem definidos — `telemetry/hooks/session-end-llma.py` · `build_events`
✓ Pacote Python sem dependências que monta eventos de analytics LLM e envia em lote, com arquivo de status — `telemetry/posthog_llma/__init__.py` · `send_new_events`
✓ Configuração só por variáveis de ambiente, com propriedades customizadas e modo de privacidade — `telemetry/posthog_llma/config.py` · `load_config`
✓ Script de dev que desabilita plugins do marketplace, roda uma sessão do Claude Code com --plugin-dir e reabilita ao final — `scripts/dev_test_session.py` · `MARKETPLACE_PLUGINS`

### privatenumber/get-tsconfig — descartar

- Código: 87 arquivos, 37 KB; linguagens: ts 15 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é TypeScript, não Rust, e trata apenas descoberta/parse de tsconfig. No máximo serviria como referência comportamental se o zylos precisasse resolver tsconfig em ferramentas de código, o que o plano não pede.
- Já no plano: não

✓ Encontra tsconfig.json subindo na árvore de diretórios, validando se o arquivo pertence ao projeto quando includes=true — `src/get-tsconfig.ts` · `getTsconfig`
✓ Resolve herança de extends incluindo caminhos relativos de baseUrl, outDir, rootDir e detecção de circularidade — `src/parse-tsconfig/index.ts` · `resolveExtends`
✓ Resolve extends via node_modules, package.json (campo tsconfig/exports) e Yarn PnP — `src/parse-tsconfig/resolve-extends-path.ts` · `resolveExtendsPath`
✓ Implementa resolução de caminhos do compilador (paths/baseUrl) com padrão de estrela e fallback ao baseUrl — `src/paths-matcher/index.ts` · `createPathsMatcher`
✓ Constrói matcher de arquivos de include/exclude/files com globs convertidos em regex e exclusão implícita de node_modules — `src/files-matcher.ts` · `createFilesMatcher`
✓ Cache de I/O de sistema de arquivos para evitar releituras — `src/utils/fs-cached.ts` · `Cache`
✓ Lê JSONC de tsconfig com cache — `src/utils/read-jsonc.ts` · `readJsonc`
✗ Testes extensos de resolução de extends (absoluto, relativo, symlink, node_modules) — `tests/specs/parse-tsconfig/extends/resolves/symbolic-link.spec.ts` · `index`

### prontonlp/prontonlp-plugin — descartar

- Código: 36 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore com 36 arquivos, todos .md, .css, .json e LICENSE; nenhuma extensão de código executável — `README.md` · `prontonlp-plugin`
✓ Agentes declarados apenas como arquivos de prompt Markdown (ex.: renderer HTML, resumidor de busca, corretor de temas) — `agents/pronto-html-renderer.md` · `pronto-html-renderer`
✓ Skills documentais com exemplos em Markdown e folha de dicas de ferramentas, sem implementação — `skills/pronto-company-intelligence/SKILL.md` · `pronto-company-intelligence`
✓ Arquivos de avaliação são critérios em Markdown, não testes automatizados — `skills/pronto-compare/evaluations/criteria.md` · `criteria`
✓ Configuração de servidores MCP via .mcp.json (referência a serviços externos, não cliente/servidor MCP próprio) — `.mcp.json` · `mcpServers`
✗ Definição de plugin para marketplace do Claude (plugin.json/marketplace.json), não uma biblioteca ou CLI — `.claude-plugin/plugin.json` · `plugin.json`
✗ Bytes de código por linguagem: 'nenhuma' no resumo, confirmando ausência de implementação — `LICENSE` · `Apache-2.0`

### public-transport/hafas-client — descartar

- Código: 445 arquivos, 37 KB; linguagens: js 216 arq., sh 1 arq.; licença detectada: license.md: Copyright (c) 2025, Jannis R  (modelo: license.md: Copyright (c) 2025, Jannis R (licença proprietária/custom declarada no arquivo, não MIT/ISC explícita no trecho))
- Serve ao zylos: nada diretamente: é domínio de transporte público em JavaScript. No máximo, o padrão de perfis plugáveis + parseHook reforça ideias já presentes no plano (perfis de provedor em F28, hooks no laço do agente em F37.3).
- Já no plano: 28.1–28.6 (perfis de provedores), 37.3 (ganchos do laço do agente)

✓ Fábrica createClient monta um cliente a partir de um perfil validado (validateProfile) mescladoado com defaultProfile e exige userAgent próprio, rejeitando user agents genéricos copiados da doc — `index.js` · `createClient`
✓ Implementa consultas de partidas/chegadas (_stationBoard) que formatarequisição via profile.formatStationBoardReq e ordena resultados por data — `index.js` · `_stationBoard`
✓ Busca de jornadas journeys com paginação por refs earlierRef/laterRef (ctxScr), filtros de produtos, acessibilidade e velocidade de caminhada, montando a query TripSearch — `index.js` · `journeys`
✓ Arquitetura de perfis por operadora: cada p/*/index.js exporta products com bitmasks, locale, timezone e flags de recursos (trip, radar, reachableFrom) — `p/bvg/index.js` · `profile`
✓ Mecanismo de hooks de parsing que envolvem parsers padrão para enriquecer resultados (ex.: ocupância e renomeação do Ringbahn) — `p/bvg/index.js` · `parseHook`
✓ Camada de requisição e tratamento de erro próprio com classe HafasError e código INVALID_REQUEST — `lib/errors.js` · `HafasError`
✓ Parser genérico de localização usado como base pelos perfis e sobrescrito via hooks — `parse/location.js` · `parseLocation`
✓ Retry embutido como módulo separado no topo do cliente — `retry.js` · `retry`

### pydantic/logfire-claude-plugin — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada: não há código a reaproveitar, apenas um manifesto de plugin Claude Code e uma configuração MCP apontando para o serviço externo Logfire.
- Já no plano: não

✗ Árvore contém apenas 4 arquivos (plugin.json, .mcp.json, LICENSE, README.md) e o resumo declara 'nenhuma' linguagem com bytes de código — `.claude-plugin/plugin.json` · `plugin.json`
✗ Nenhum trecho de arquivo central existe: a seção de trechos diz '(nenhum arquivo de código encontrado)', portanto não há funções, structs ou mecanismos a citar — `README.md` · `README.md`
✗ O único arquivo além do manifesto do plugin e da licença é a configuração de servidor MCP para uso no Claude Code, sem implementação própria — `.mcp.json` · `.mcp.json`
✗ O repositório é um plugin empacotado para o Claude Code, não uma biblioteca ou ferramenta executável — `.claude-plugin/plugin.json` · `plugin.json`

### pyenv/pyenv — descartar

- Código: 1851 arquivos, 36 KB; linguagens: py 6 arq., sh 6 arq., h 1 arq., c 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada: é um gerenciador de versões de Python para shell, sem mecanismo reaproveitável para agentes, execução sandboxada ou cockpit do zylos.
- Já no plano: não

✓ Middleware pyenv despacha comandos para scripts libexec e define variáveis de ambiente do shim — `libexec/pyenv` · `pyenv`
✓ Plugin python-build mantém definições de build para centenas de versões do Python — `plugins/python-build/bin/python-build` · `python-build`
✓ Rehash recria shims a partir dos executáveis das versões instaladas, com fases listadas no perfil — `tools/bench/profile-rehash.sh` · `create_prototype_shim`
✓ Benchmark mede o tempo de init do pyenv contando forks de subprocessos via xtrace — `tools/bench/bench.sh` · `count_forks_in_trace`
✓ Fixture cria layout realista de versions/ com virtualenvs e symlinks para profiling — `tools/bench/make-fixture.sh` · `make_venv`
✓ Builtin realpath em C usa struct builtin do bash para resolver symlinks — `src/realpath.c` · `realpath_builtin`
✗ Comando version-name resolve a versão ativa do Python a partir de arquivos de versão — `libexec/pyenv-version-name` · `pyenv-version-name`

### pypa/wheel — descartar

- Código: 54 arquivos, 56 KB; linguagens: py 15 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI de wheel com subcomandos registrados em pacote dedicado — `src/wheel/_commands/__init__.py` · `main`
✓ Comando convert converte eggs legados em wheels — `src/wheel/_commands/convert.py` · `convert`
✓ Geração do comando bdist_wheel com tags de plataforma/ABI via sysconfig e packaging.tags — `src/wheel/_bdist_wheel.py` · `get_abi_tag`
✓ Conversão de PKG-INFO/egg-info em Metadata 2.1 com Requires-Dist — `src/wheel/_metadata.py` · `pkginfo_to_metadata`
✓ Leitura de .whl verificando hashes SHA-256 do RECORD contra cada arquivo lido — `src/wheel/wheelfile.py` · `WheelFile`
✓ Parsing de headers Mach-O/FAT para extrair versão mínima do macOS na tag da plataforma — `src/wheel/macosx_libfile.py` · `extract_macosx_min_system_version`
✓ Compatibilidade retroativa: bdist_wheel virou wrapper deprecado que reexporta de setuptools — `src/wheel/bdist_wheel.py` · `bdist_wheel`

### quantuminkdev/claude-discord-status — descartar

- Código: 33 arquivos, 25 KB; linguagens: ts 9 arq., mjs 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Daemon que ponteia hooks do Claude Code para o Discord Rich Presence, com timer de ociosidade de 5 minutos que encerra o processo quando não há sessões ativas — `src/daemon/index.ts` · `main`
✓ Gerenciador de estado de múltiplas sessões que escolhe a sessão mais recentemente ativa, com poda de sessões ociosas e de sessões cujo processo dono morreu (verificação via process.kill(pid, 0)) — `src/daemon/state-manager.ts` · `StateManager`
✓ Cliente Discord RPC com reconexão automática a cada 15 s recriando o client e respeitando o limite de 1 atualização de presença por 15 s — `src/daemon/discord-client.ts` · `DiscordClient`
✓ Servidor NDJSON sobre socket Unix (named pipe no Windows) que recebe mensagens de hooks e valida o tipo com type guard — `src/daemon/socket-server.ts` · `SocketServer`
✓ Mapeamento de nome de ferramenta do Claude Code para ação/categoria legível (editing, running, exploring) para exibir no Discord — `src/shared/platform.ts` · `mapToolToAction`
✓ Resolução de caminhos por plataforma: socket em named pipe '\\.\pipe\claude-discord-status' no Windows e arquivo .sock em ~/.claude/plugins/data no restante — `src/shared/constants.ts` · `getSocketPath`
✗ Hooks de ciclo de vida do plugin (session-start, post-tool-use, session-end, user-prompt-submit, cwd-changed) que enviam mensagens ao daemon via cliente IPC — `hooks/lib/ipc-client.mjs` · `ipc-client.mjs`

### querit-ai/claude-querit — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Definição de skill em Markdown, não código — `skills/querit-search/SKILL.md` · `querit-search`
✗ Repositório sem linguagens de programação: nenhum byte de código, apenas documentação e arquivos de configuração de plugin — `README.md` · `SKILL.md não contém implementação; árvore não lista nenhum .rs/.py/.ts`
✗ Manifesto de plugin do Claude, só metadados — `.claude-plugin/plugin.json` · `plugin.json`
✗ Manifesto de marketplace, só metadados — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Arquivo de evals em JSON, sem executor ou harness de avaliação no repositório — `evals/evals.json` · `evals.json`
✗ Checklist de submissão, documento de processo sem código — `SUBMISSION_CHECKLIST.md` · `SUBMISSION_CHECKLIST.md`
✗ Exemplo de teste em documento, não teste automatizado — `TEST_EXAMPLE.md` · `TEST_EXAMPLE.md`
✗ Licença MIT presente, mas irrelevante sem código aproveitável — `LICENSE` · `LICENSE`

### quinn-rs/quinn — descartar

- Código: 151 arquivos, 77 KB; linguagens: rs 88 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 OU MIT (licença dupla, LICENSE-APACHE e LICENSE-MIT))
- Serve ao zylos: Nada diretamente: o zylos não precisa de transporte QUIC próprio; o item 32.12 já adota iroh (que usa quinn por baixo) para acesso P2P. No máximo serve como referência de engenharia (núcleo determinístico separado do I/O, fuzzing de parser, runtime abstraído), padrões que o plano já praticar em outras fases.
- Já no plano: não (indiretamente via 32.12/iroh, mas nada de quinn em si)

✓ Implementação QUIC em Rust separada em três crates: protocolo determinístico sem I/O, camada async e camada UDP com recursos de kernel (GSO/GRO, ECN, IP_RECVORIGDSTADDR) — `quinn/src/lib.rs` · `Endpoint`
✓ O núcleo quinn-proto é totalmente determinístico, sem código de rede nem timestamps do SO, para permitir testes e bindings C/C++ — `quinn-proto/src/lib.rs` · `Connection`
✓ Camada UDP expõe offload de segmentação, endereço de destino exato dos pacotes recebidos, ECN e detecção de MTU com degradação graciosa por plataforma (unix, linux, windows, wasi, apple_fast) — `quinn-udp/src/lib.rs` · `UdpSocketState`
✓ Configuração do endpoint cobre geração de CID plugável (para balanceadores stateless), chave HMAC de stateless reset, versões QUIC suportadas e grease do bit QUIC — `quinn-proto/src/config/mod.rs` · `EndpointConfig`
✓ Múltiplos controladores de congestionamento plugáveis (CUBIC, BBR, New Reno) atrás de uma trait de fábrica — `perf/src/lib.rs` · `CongestionAlgorithm`
✓ Runtime async abstraído atrás de uma trait própria, com implementações Tokio e Smol selecionáveis por feature — `quinn/src/runtime/mod.rs` · `Runtime`
✓ Alvos de fuzzing dedicados para decodificação de pacotes, parâmetros de transporte, stream IDs e streams — `fuzz/fuzz_targets/packet.rs` · `PartialDecode`
✗ Licença dupla Apache-2.0/MIT presente por crate (LICENSE-APACHE e LICENSE-MIT na raiz e nos subcrates), apesar do resumo indicar ausência de arquivo de licença genérico — `quinn/LICENSE-MIT` · `QuicClientConfig`

### qwwzdyj/hackflow-ppt-skill — descartar

- Código: 17 arquivos, 36 KB; linguagens: py 5 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline em Python que monta um PPTX 16:9 a partir de imagens de slides com python-pptx — `scripts/assemble_pptx.py` · `slide_sort_key`
✓ Gera prompts de imagem a partir de um plano JSON de slides, escolhendo um estilo de template — `scripts/make_prompts.py` · `load_plan`
✓ Biblioteca de 6 estilos de prompt com registro embutido e suporte a estilos customizados em JSON — `scripts/styles.py` · `SlideStyle`
✓ Cliente HTTP assíncrono que chama API de geração de imagem com concorrência, retentativas exponenciais e extração de base64 da resposta — `plugins/hackflow-ppt/lib/generate.py` · `generate_slide_image`
✓ Extrai recursivamente a imagem inline do corpo JSON da resposta da API — `plugins/hackflow-ppt/lib/generate.py` · `_extract_image`
✓ Montagem alternativa do PPTX dentro do plugin, com relatório JSON do resultado — `plugins/hackflow-ppt/lib/generate.py` · `assemble_pptx`
✓ Instalação via shell script que só valida dependências pip e importa módulos — `install.sh` · `list_styles_summary`

### rahilp/second-brain-browser-extension — descartar

- Código: 21 arquivos, 13 KB; linguagens: js 3 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Extensão captura título, URL e seleção da aba ativa e envia via POST para `${workerUrl}/capture` com Bearer token — `entrypoints/popup/main.js` · `buildContent`
✓ Detecção de duplicidade feita pelo worker remoto: resposta com `duplicate` e `score`, e a extensão apenas exibe o resultado — `entrypoints/background.js` · `flashBadge`
✓ Configuração de workerUrl e authToken salvos em browser.storage.sync, validados chamando `/count` — `entrypoints/setup/main.js` · `handleConnect`
✓ Comando de teclado 'quick-capture' que captura a página sem abrir o popup, injetando script na aba — `wxt.config.ts` · `defineConfig`
✓ Toast de notificação injetado direto no DOM da página via browser.scripting.executeScript — `entrypoints/background.js` · `notify`
✓ Lista de URLs restritas (chrome://, about: etc.) bloqueadas antes da captura — `entrypoints/popup/main.js` · `isRestrictedUrl`
✗ Manifest com permissões amplas host_permissions <all_urls> e permissões activeTab, storage, scripting — `wxt.config.ts` · `defineBackground`

### rationaleyes/claude-business-plugins — descartar

- Código: 33 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório não contém nenhum arquivo de código; bytes de código por linguagem aparecem como 'nenhuma' e o resumo diz 'nenhum arquivo de código encontrado' — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Os comandos são arquivos Markdown de prompt (não implementação), ex.: revisão de marca e plano de campanha — `marketing-life-sciences/commands/_campaign-plan.md` · `_campaign-plan.md`
✗ As skills são só documentos de instrução em Markdown, sem lógica — `marketing-life-sciences/skills/brand-voice/SKILL.md` · `SKILL.md`
✗ Conteúdo voltado a domínio específico (marketing em ciências da vida), com manual em PDF e Markdown — `docs/marketing-life-sciences/handbook.md` · `handbook.md`
✗ Definições de conformidade regulatória como texto de referência (FDA/EMA), sem código que as aplique — `marketing-life-sciences/skills/regulatory-compliance/references/fda-promotional-rules.md` · `fda-promotional-rules.md`
✗ Arquivo de configuração de plugin do Claude (marketplace), que não traz lógica reaproveitável — `marketing-life-sciences/.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração MCP apenas como JSON declarativo, sem servidor MCP implementado — `marketing-life-sciences/.mcp.json` · `.mcp.json`

### rayanht/metal-lsp — descartar

- Código: 64 arquivos, 32 KB; linguagens: h 20 arq., ts 6 arq., mjs 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.18 (inteligência de código via LSP) já cobre o uso de LSP no zylos; nada deste repo, específico de Metal/clangd no VS Code, acrescenta além disso

✓ Lança o binário clangd com índice em segundo plano como language server para arquivos .metal — `src/client.ts` · `startClient`
✓ Gera e mantém bloco de configuração .clangd delimitado por marcadores, respeitando config do usuário — `src/config.ts` · `updateClangdConfig`
✓ Detecta se há SDK Metal real via xcrun; em outros sistemas cai para stubs de headers — `src/sdk.ts` · `detectSdk`
✓ Compat header mapeia palavras-chave do Metal para C++ com macros (device→volatile, constant→const) para o clangd parsear — `headers/metal_compat.h` · `as_type`
✓ Parser puro e unit-testável de linhas de diagnóstico no formato clang — `src/diagnosticParser.ts` · `parseDiagnosticLine`
✓ Subclasse de LanguageClient que evita conflito de registro de comandos com extensões clangd existentes — `src/client.ts` · `MetalLanguageClient`
✗ Compila shaders Metal com xcrun no salvamento e converte stderr em diagnósticos do editor — `src/compiler.ts` · `MetalCompiler.compileFile`

### redhat-developer/vscode-java — descartar

- Código: 214 arquivos, 53 KB; linguagens: ts 61 arq., mjs 10 arq., tsx 5 arq., py 1 arq., js 1 arq.; licença detectada: LICENSE: Eclipse Public License - v 2.0  (modelo: Eclipse Public License - v 2.0)
- Serve ao zylos: nada
- Já no plano: 37.18 (inteligência de código via LSP) já cobre o único padrão relevante; o resto é cliente Java/VS Code fora do escopo

✓ Estende LanguageClient para emitir eventos de início/fim de cada requisição LSP com duração e tamanho do resultado (rastro de chamadas) — `src/TracingLanguageClient.ts` · `TracingLanguageClient`
✓ Expõe API pública da extensão com status, modo do servidor, eventos de classpath/importação de projetos e promises de serverReady/serverRunning — `src/apiManager.ts` · `ApiManager`
✓ Descobre e seleciona arquivos de build (Maven/Gradle) no workspace, resolvendo conflito de ferramenta de build por pasta — `src/buildFilesSelector.ts` · `BuildFileSelector`
✓ Scripts de build/baixa do servidor de linguagem JDT (download do snapshot, build via mvnw, watch com chokidar) — `scripts/server.mjs` · `downloadServer`
✓ UI de refatoração 'mudar assinatura' como webview React que comunica com a extensão via postMessage — `src/webview/changeSignature/App.tsx` · `App`
✓ Script CLI que orquestra comandos de JRE, Lombok, servidor, ambiente de teste e release — `scripts/index.mjs` · `main`
✓ Painel webview de dashboard mostrando JVMs, com comunicação por protocolo de webview — `src/webview/dashboard/index.tsx` · `Dashboard`

### packages/githubcli-archive-keyring.gpg — indisponível

repositório inexistente ou privado

### repos/cli — indisponível

repositório inexistente ou privado
