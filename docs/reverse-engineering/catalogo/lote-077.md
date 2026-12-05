# Catálogo — lote 077

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 5 · descartar 42 · indisponível 3 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [mmastrac/rust-ctor](https://github.com/mmastrac/rust-ctor) | garimpar | Código real e maduro de registro em tempo de carregamento via seções de linker, reaproveitável para auto-registro de ferramentas/plugins/MCP sem registry central |
| 2 | [nadimtuhin/claude-token-optimizer](https://github.com/nadimtuhin/claude-token-optimizer) | garimpar | CLI real em JavaScript que mede, comprime e audita tokens de arquivos de instruções (CLAUDE.md) e hooks do Claude Code; mecanismo pequeno mas concreto, útil como referência para eficiência de tokens e manutenção do arquivo de instruções do zylos. |
| 3 | [narsil/esaxx-rs](https://github.com/narsil/esaxx-rs) | garimpar | Código Rust real e testado de array de sufixos/ESA (extração de substrings frequentes, base do SentencePiece), mas utilidade ao zylos é marginal e indireta. |
| 4 | [nesquena/hermes-webui](https://github.com/nesquena/hermes-webui) | garimpar | Web UI Python madura para agentes (HTTP puro, sem framework) com mecanismos concretos de backpressure, drenagem de encerramento, health markers e MCP que servem de referência ao gateway/cockpit do zylos, embora a maior parte já esteja coberta pelo plano. |
| 5 | [ronenmars/claude-code-ui](https://github.com/ronenmars/claude-code-ui) | garimpar | Código real de watcher de sessões do Claude Code (TypeScript) com máquina de estados via hooks, parser de JSONL e stream publicável; útil como referência para rastro/sessões e monitor de execuções do zylos, mas não cobre mecanismos que o plano já não preveja. |
| 6 | [microsoft/sarif-tutorials](https://github.com/microsoft/sarif-tutorials) | descartar | É um tutorial/documentação em Markdown com amostras SARIF, sem código real reaproveitável para o zylos. |
| 7 | [microsoft/vcpkg](https://github.com/microsoft/vcpkg) | descartar | vcpkg é o gerenciador de pacotes C++ da Microsoft (ports/portfile.cmake + bootstrap); nada do seu código Rust/C++ serve aos agentes do zylos, que não empacotam bibliotecas nativas. |
| 8 | [miolini/autoresearch-macos](https://github.com/miolini/autoresearch-macos) | descartar | Script Python de pré-treino de LLM em macOS/Metal, sem relação com agentes de IA em Rust do zylos e sem licença. |
| 9 | [mm2/little-cms](https://github.com/mm2/little-cms) | descartar | Biblioteca C madura de gerenciamento de cor (ICC/CIECAM02), sem relação com agentes de IA; nenhum mecanismo aproveitável pelo zylos. |
| 10 | [mmastrac/linktime](https://github.com/mmastrac/linktime) | descartar | É infraestrutura de macros/linker sections (ctor/dtor, coleta de estáticos), sem qualquer relação com agentes de IA, gateway, cockpit ou coordenação; nada no plano cobre nem precisa disso. |
| 11 | [mozilla/diversity](https://github.com/mozilla/diversity) | descartar | Repositório sem nenhum código: 72 arquivos, todos Markdown/documentos e templates de governança de comunidade, zero bytes de código em qualquer linguagem. |
| 12 | [mrpuls/local-ci](https://github.com/mrpuls/local-ci) | descartar | CI local em Go/Docker com UI Vue; categoria DESIGN_E_UI não bate, é executor de pipelines com Docker (plano zylos é executar sem Docker, F17) e não tem código Rust/agentes aproveitável. |
| 13 | [mystor/synstructure](https://github.com/mystor/synstructure) | descartar | Crate de infraestrutura de proc-macros (helpers para escrever #[derive] com syn/quote), sem relação com agentes de IA, gateway, cockpit, sandbox ou qualquer área do zylos; a categoria DESIGN_E_UI estava errada. |
| 14 | [n1t0/unicode-normalization](https://github.com/n1t0/unicode-normalization) | descartar | Crate de utilitário Unicode maduro e genérico (unicode-normalization-alignments), sem relação com agentes de IA; o zylos pode depender dele via crates.io, mas nada aqui é mecanismo novo para o plano. |
| 15 | [ncbi/sra-tools](https://github.com/ncbi/sra-tools) | descartar | É um toolkit C/C++ de bioinformática (download/dump de dados de sequenciamento SRA) sem qualquer relação com agentes de IA, gateway de modelos, MCP, sandbox para código de agentes ou UI; nada do mecanismo interno é reaproveitável ao zylos. |
| 16 | [nf-core/atacseq](https://github.com/nf-core/atacseq) | descartar | Pipeline Nextflow de bioinformática (ATAC-seq) sem qualquer relação com agentes de IA em Rust; não há mecanismo reaproveitável ao zylos. |
| 17 | [noahshinn/reflexion](https://github.com/noahshinn/reflexion) | descartar | Código de pesquisa acadêmica em Python (scripts de experimento com OpenAI antigo e logs/joblib de benchmarks), sem mecanismo reutilizável em Rust que o plano já não cubra. |
| 18 | [nugine/const-str](https://github.com/nugine/const-str) | descartar | Crate utilitário de macros para operações de string em tempo de compilação; nada se conecta a agentes, gateway, sandbox, MCP ou qualquer área do plano do zylos. |
| 19 | [nvzqz/static-assertions-rs](https://github.com/nvzqz/static-assertions-rs) | descartar | Biblioteca de macros de asserção em tempo de compilação para Rust, sem relação com agentes de IA, gateways, MCP ou qualquer área do plano zylos. |
| 20 | [ocherry341/tmux-cc-state](https://github.com/ocherry341/tmux-cc-state) | descartar | Repositório sem nenhum código real: apenas um README.md, zero bytes de código e sem licença. |
| 21 | [onmyway133/blog](https://github.com/onmyway133/blog) | descartar | Não há código real: só README, imagens de artigos de blog e .github — nada aproveitável para o zylos. |
| 22 | [oreparaz/dudect](https://github.com/oreparaz/dudect) | descartar | Biblioteca C de teste de tempo constante (dudect) sem relação com agentes de IA do zylos, categoria DESIGN_E_UI incorreta e plano não cobre nem precisa disso. |
| 23 | [ossobuffo/jura](https://github.com/ossobuffo/jura) | descartar | É um repositório de fonte tipográfica (fonte Jura, Glyphs/SFD, OTF/TTF/WOFF2), sem qualquer código Rust ou relacionado a agentes; categoria DESIGN_E_UI não serve ao zylos. |
| 24 | [paholg/typenum](https://github.com/paholg/typenum) | descartar | Biblioteca madura de aritmética em nível de tipos (typenum), sem relação com agentes de IA, gateway, ferramentas ou qualquer subsistema do zylos. |
| 25 | [papercups-io/papercups](https://github.com/papercups-io/papercups) | descartar | Plataforma de atendimento ao cliente em Elixir/Phoenix/React, sem nenhum mecanismo aproveitável para o núcleo Rust de agentes do zylos |
| 26 | [petermr/pygetpapers](https://github.com/petermr/pygetpapers) | descartar | CLI Python de download de artigos científicos de repositórios acadêmicos, sem relação com agentes de IA, gateway de modelos, sandbox ou qualquer mecanismo do zylos. |
| 27 | [pimzino/claude-code-spec-workflow](https://github.com/pimzino/claude-code-spec-workflow) | descartar | É um kit de templates/comandos Markdown e dashboard web para o Claude Code em TypeScript; não há mecanismo genérico reaproveitável que o plano do zylos ainda não cubra. |
| 28 | [platformdirs/platformdirs](https://github.com/platformdirs/platformdirs) | descartar | Biblioteca Python madura para resolver caminhos de diretórios por plataforma (XDG/Windows/macOS/Android/iOS), útil como referência conceitual mas não é Rust nem mecanismo reaproveitável ao zylos, que já trata de dados/config/estado no próprio plano. |
| 29 | [pseitz/lz4_flex](https://github.com/pseitz/lz4_flex) | descartar | Código real e maduro de compressão LZ4 em Rust puro, mas é utilitário de compressão sem relação com agentes de IA; o plano já cobre compressão apenas como dependência, não como mecânica a assimilar. |
| 30 | [pubnub/react-chat-components](https://github.com/pubnub/react-chat-components) | descartar | Biblioteca de componentes de UI de chat para React/React Native sobre o PubNub, sem mecanismo reaproveitável para um backend Rust de agentes; o cockpit do zylos é Leptos próprio (F23). |
| 31 | [pypa/setuptools](https://github.com/pypa/setuptools) | descartar | Ferramenta de empacotamento Python (build de sdist/wheel, compiladores C, shim de distutils); nada intersecciona com gateway de modelos, agentes, sandbox de execução ou MCP do zylos. |
| 32 | [python-pillow/pillow](https://github.com/python-pillow/pillow) | descartar | Biblioteca de manipulação de imagens em Python/C, sem qualquer relação com agentes de IA, gateways de modelos, MCP, SOAR ou qualquer mecanismo do zylos. |
| 33 | [r-efi/r-efi](https://github.com/r-efi/r-efi) | descartar | Biblioteca de constantes e tipos C-ABI da especificação UEFI, sem qualquer relação com agentes de IA, gateway, sandbox de aplicação ou cockpit do zylos. |
| 34 | [rokicool/gsd-opencode](https://github.com/rokicool/gsd-opencode) | descartar | É um pacote npm de distribuição/prompts/agentes em Markdown para OpenCode, sem mecanismo reaproveitável em Rust que o plano já não cubra; licença ausente no repositório raiz. |
| 35 | [rrkkee015/frontend-fundamentals](https://github.com/rrkkee015/frontend-fundamentals) | descartar | Repositório de documentação/tutorial de frontend (VitePress, React/Vue) com plugin Claude de skills de revisão; nada de Rust, agentes com gateway, MCP, sandbox ou mecanismo reaproveitável ao zylos. |
| 36 | [rust-lang/cc-rs](https://github.com/rust-lang/cc-rs) | descartar | cc-rs é a biblioteca canônica de build scripts para compilar C/C++ no Cargo — utilidade de infra de build, sem relação com agentes de IA, gateway, cockpit, sandbox de execução de agentes ou qualquer área do plano do zylos |
| 37 | [rust-lang/cmake-rs](https://github.com/rust-lang/cmake-rs) | descartar | Build-dependency para rodar o cmake em build scripts de Cargo; nada relacionado a agentes, gateway, sandbox de execução de código de agentes ou qualquer área do zylos. |
| 38 | [rust-lang/pkg-config-rs](https://github.com/rust-lang/pkg-config-rs) | descartar | Crate de build-dependency para invocar pkg-config em build scripts; nada a ver com agentes de IA, gateway, cockpit ou execução de código do zylos. |
| 39 | [rust-lang/regex](https://github.com/rust-lang/regex) | descartar | Biblioteca madura de expressões regulares sem qualquer relação com agentes de IA, UI/design ou qualquer mecanismo do domínio do zylos. |
| 40 | [rust-lang/rustc-hash](https://github.com/rust-lang/rustc-hash) | descartar | Biblioteca minúscula de hashing não criptográfico (FxHash) sem relação com agentes de IA; nada além do que já se obtém usando a crate como dependência comum. |
| 41 | [rust-num/num-bigint](https://github.com/rust-num/num-bigint) | descartar | Biblioteca madura de inteiros de precisão arbitrária, sem relação com agentes de IA, gateway, cockpit, SOAR ou qualquer mecanismo do zylos. |
| 42 | [rust-num/num-complex](https://github.com/rust-num/num-complex) | descartar | Biblioteca matemática de números complexos madura e alheia a agentes de IA; nada no plano do zylos pede aritmética complexa. |
| 43 | [rust-num/num-integer](https://github.com/rust-num/num-integer) | descartar | Biblioteca matemática genérica (inteiros, GCD, raízes, média sem overflow), sem qualquer relação com agentes de IA, gateway, execução sandbox ou orquestração do zylos. |
| 44 | [rust-num/num-traits](https://github.com/rust-num/num-traits) | descartar | Biblioteca genérica de traits numéricos (Zero, One, casts, floats) sem qualquer relação com agentes, gateway, MCP, sandbox ou qualquer eixo do zylos. |
| 45 | [rust-random/rand_core](https://github.com/rust-random/rand_core) | descartar | Biblioteca genérica de traits de RNG em Rust; código real e de qualidade, mas sem relação com agentes de IA, gateway, sandbox, memória/RAG ou qualquer área do zylos. |
| 46 | [rustcrypto/asm-hashes](https://github.com/rustcrypto/asm-hashes) | descartar | Wrappers FFI finos de funções de compressão de hash em assembly (MD5, SHA-1, SHA-2, Whirlpool), sem qualquer relação com agentes de IA, gateway, CLI, cockpit ou qualquer componente do zylos. |
| 47 | [rustcrypto/signatures](https://github.com/rustcrypto/signatures) | descartar | Biblioteca de criptografia de assinaturas (ECDSA/Ed25519/ML-DSA etc.), nada ligado a agentes, gateway ou orquestração; o zylos no máximo a consumiria como dependência pronta do item 35.4, não como código a garimpar. |
| 48 | [monzphere/zabbix-module-builder](https://github.com/monzphere/zabbix-module-builder) | indisponível | repositório inexistente ou privado |
| 49 | [nextlevelbuilder/u](https://github.com/nextlevelbuilder/u) | indisponível | repositório inexistente ou privado |
| 50 | [org/frontend](https://github.com/org/frontend) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### mmastrac/rust-ctor — garimpar

- Código: 419 arquivos, 91 KB; linguagens: rs 47 arq., sh 17 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT e Apache-2.0 (arquivos LICENSE-APACHE e LICENSE-MIT nos crates))
- Serve ao zylos: Pode servir como dependência para auto-registro de ferramentas, skills e plugins do zylos: cada crate registra suas ferramentas numa seção de linker e o gateway coleta tudo sem lista manual, reduzindo o catálogo central do 35.4/32.9. Também útil para hooks de inicialização do daemon (20.1) e encerramento limpo (18.7) via dtor.
- Já no plano: não

✓ Macro #[ctor] registra funções executadas antes do main usando seções de linker específicas por plataforma (.init_array, .CRT$XCU no Windows, __mod_init_func no Apple) — `ctor/src/lib.rs` · `__register_ctor`
✓ Coletor que varre e executa construtores em ordem de prioridade, com guarda atômica para evitar execução dupla entre versões do crate — `ctor/src/lib.rs` · `run_constructors`
✓ Crate dtor análogo para destrutores no fim da execução, com escolha de método por plataforma (atexit/__cxa_atexit/at_module_exit) — `dtor/src/lib.rs` · `run_destructors`
✓ Crate link-section fornece seções tipadas e mutáveis de linker, com formas declarativas (macro_rules) que dispensam proc-macro — `link-section/src/lib.rs` · `TypedSection`
✓ Crate scattered-collect implementa coleções (slice, map, set) populadas por itens espalhados via #[scatter]/#[gather] nas seções de linker — padrão de registro distribuído — `scattered-collect/src/lib.rs` · `ScatteredMap`
✓ Testes de expansão por plataforma (darwin, linux, windows) e testes de erro com .stderr confirmam suporte multi-alvo incluindo wasm32 e AIX — `dtor/tests/expand-windows/dtor.expanded.rs` · `dtor`
✓ Gera nomes de símbolo/estáticos com hash de localização via proc-macro para seções seguras e colisão-free — `linktime-proc-macro/src/lib.rs` · `__LOCATIONHASH__`
✓ Suporte a execução manual de construtores em ambientes sem .init_array (UEFI), com estado atômico reentrância-safe — `ctor/src/lib.rs` · `Constructor`

### nadimtuhin/claude-token-optimizer — garimpar

- Código: 99 arquivos, 51 KB; linguagens: sh 17 arq., js 16 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As regras de compressão determinística de Markdown e a auditoria de tamanho do arquivo de instruções (teto de tokens, seções obsoletas, CI com exit 1) mapeiam para os itens 37.2 (ZYLOS.md) e 25.2 (eficiência de tokens) do zylos, como referência de design. Os hooks shell de guarda e relatório de tokens ilustram o laço do agente (37.3), mas em JS/sh para o ecossistema Claude Code, não portáveis direto ao Rust.
- Já no plano: parcialmente: 37.2 (arquivo de instruções), 25.2 (eficiência de tokens), 37.3 (ganchos do laço)

✓ CLI com comandos measure, compress, prune, audit, diff e hooks que operam sobre CLAUDE.md e arquivos auto-carregados — `src/cli.js` · `run`
✓ Compressão determinística de Markdown: colapso de SVG inline, remoção de linhas em branco extras, encurtamento de fences e truncamento de listas longas preservando blocos em code fence — `src/commands/compress.js` · `applyCompressionRules`
✓ Auditoria verificável de saúde do arquivo de instruções: contagem de tokens abaixo de 600, sem tarefas concluídas nem notas de sessão, com modo JSON e exit 1 para CI — `src/commands/audit.js` · `checkClaudeMdContent`
✓ Medição de tokens antes/depois comparando arquivos auto-carregáveis atuais com a estrutura enxuta gerada pelo init, calculando economia percentual — `src/commands/measure.js` · `buildReport`
✓ Geração de estrutura enxuta de documentação (.claudeignore, COMMON_MISTAKES, QUICK_START, ARCHITECTURE_MAP, docs/INDEX.md) com merge idempotente em CLAUDE.md existente — `src/commands/init.js` · `appendCtoSections`
✓ Instalador de hooks shell (guards pré-ferramenta, relatório de tokens por sessão, injeção de contexto no prompt) que gera o bloco de settings.json — `src/commands/hooks.js` · `buildSettingsBlock`
✓ Verificação de cobertura de .claudeignore para pastas de sessão, completions, archive e arquivos de regras de outros agentes, com auto-fix — `src/commands/audit.js` · `checkIgnoreContent`
✓ Comparação de tokens entre arquivo e backup .bak com relatório de delta — `src/commands/diff.js` · `computeDiff`

### narsil/esaxx-rs — garimpar

- Código: 18 arquivos, 58 KB; linguagens: rs 6 arq., cpp 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco: o único uso plausível é apoiar o fatiamento/estatística de substrings frequentes do motor de memória e RAG (F22, itens 22.3-22.4) ou futura tokenização local de textos, mas o plano já cobre fatiamento estrutural com FTS5 e sqlite-vec. Não há mecanismo de agente, gateway, sandbox ou MCP aqui.
- Já no plano: parcial: F22 (22.3, 22.4) cobre busca híbrida e fatiamento; extração de substrings frequentes não aparece no índice

✓ Expõe função que constrói array de sufixos e itera substrings com frequência, com versão pura em Rust e versão via C++ compilado com cc — `src/lib.rs` · `suffix_rs`
✓ Implementação segura em Rust do algoritmo SA-IS para array de sufixos, com indução e recursão de nomes — `src/sais.rs` · `saisxx`
✓ Constrói a árvore de sufixos via PLCP e pilha, retornando o número de nós do ESA — `src/esa.rs` · `suffixtree`
✓ Iterator sobre pares (substring, frequência) derivado dos arrays l/r/d do ESA — `src/lib.rs` · `SuffixIterator`
✓ Testes que validam sa, l, r, d e contagem de nós para 'abracadabra' e texto longo — `src/lib.rs` · `test_esaxx_rs`
✓ Compila o esaxx.cpp original com cc quando a feature cpp está ativa, com caminho especial para macOS — `build.rs` · `main`
✓ Benchmarks criterion comparando as versões C++ e Rust em texto curto e em arquivo de 80 mil — `benches/bench_suffix.rs` · `criterion_benchmark`
✓ Tipos que trocam char por u32 para evitar bug de underflow na recursão do SA-IS — `src/types.rs` · `StringT`

### nesquena/hermes-webui — garimpar

- Código: 2679 arquivos, 158 KB; linguagens: py 97 arq., sh 6 arq., ps1 2 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Padrões operacionais do gateway servindo o cockpit: backpressure de aceitação com 503 de overflow, drain de encerramento com orçamento (refina F18.7/F20), health markers contra serviço estranho na porta (18.8) e o gate de lint de runtime como analogia ao detector de simulação (13.5). O MCP server mostra como expor sessões/projetos como ferramentas, reforçando 27.4 e 31.2.
- Já no plano: 18.7, 18.8, 20.1-20.7, 27.2/27.4, 31.2, 13.5, 23.4; a arquitetura geral de web UI de agente está coberta por F23 (cockpit Leptos) e F37 (37.4, 37.19)

✓ Servidor HTTP escrito com ThreadingHTTPServer do stdlib, com limite de workers por semáforo BoundedSemaphore e resposta 503 de overflow para rejeitar sobrecarga sem derrubar o processo — `server.py` · `QuietHTTPServer`
✓ Encerramento com drenagem limitada: primeiro SIGTERM inicia um drain com orçamento em segundos, marca execuções como interrompidas e só depois escalam para SIGKILL — `server.py` · `ShutdownDrain`
✓ Sonda de saúde que distingue a própria instância de um serviço estranho na mesma porta por marcadores no corpo do JSON (server_started_at, sessions) e aceita resposta degradada 503 — `bootstrap.py` · `_health_ok`
✓ MCP server em stdio que expõe projetos e sessões do WebUI como ferramentas para qualquer agente MCP, com escopo por perfil e autenticação por cookie reutilizado — `mcp_server.py` · `handle_list_sessions`
✓ Daemonctl em bash com start/stop/status/logs, pidfile, parse do orçamento de drain espelhando a função Python equivalente e suporte a Windows via taskkill — `ctl.sh` · `_shutdown_drain_budget_seconds`
✓ Ativação antecipada do agente gerenciado no startup, resolvendo o diretório do agente antes de qualquer import sensível a perfil para evitar re-exec tardio quebrado — `managed_agent_startup.py` · `activate_managed_agent`
✓ Launcher PowerShell nativo para Windows que carrega .env, encontra Python e resolve o diretório padrão do Hermes sem passar pelo bootstrap que recusa a plataforma — `start.ps1` · `Test-HermesWebuiState`
✓ Gate de lint dedicado a erros de runtime que só aparecem na execução no navegador (reassign de const, assign a binding de import), com regras escolhidas para não ter falso positivo na árvore limpa — `eslint.runtime-guard.config.mjs` · `no-const-assign`

### ronenmars/claude-code-ui — garimpar

- Código: 58 arquivos, 47 KB; linguagens: ts 21 arq., tsx 7 arq., sh 5 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (uso restrito por padrão; precisaria de permissão do autor para copiar código))
- Serve ao zylos: A ideia de derivar estado de execução (trabalhando/aguardando aprovação/ocioso) combinando o log JSONL com sinais de hooks é uma referência direta para o rastro do agente (14.6) e para o painel de agentes paralelos com monitor de execuções (32.10, 37.14). O mecanismo de publicar sessões num stream durável consumível pela UI é análogo ao gateway servindo o cockpit (18.5, 27.19) e pode inspirar eventos SSE. Nada disso é código Rust reaproveitável diretamente, apenas padrões e heurísticas (extração de tool_use pendente, resumo por IA, agrupamento por repositório/worktree).
- Já no plano: parcial: 14.6, 18.5, 18.8, 23.9, 27.19, 32.10, 34.2, 35.1 e 37.14 já cobrem rastro, stream de eventos e monitor de execuções; a novidade é a detecção de estado por hooks + parser do JSONL, que dialoga com 37.3 e 37.19

✓ Daemon assiste logs de sessão do Claude Code em ~/.claude/projects e emite eventos de sessão com debounce, agrupando por repositório e cwd — `packages/daemon/src/cli.ts` · `SessionWatcher`
✓ Servidor publica estado das sessões num Durable Stream (append de eventos insert/update/delete) com resumo gerado por IA — `packages/daemon/src/server.ts` · `StreamServer`
✓ Watcher deriva estado da sessão (working/waiting/approval/idle) combinando parser do JSONL com sinais gravados por hooks do Claude Code — `packages/daemon/scripts/setup-hooks.sh` · `PermissionRequest`
✓ Extrai saída recente da sessão (últimas mensagens e tool_use formatados) para exibição ao vivo, incluindo ferramenta pendente — `packages/daemon/src/server.ts` · `extractPendingTool`
✓ Detecta repo/branch do diretório de trabalho lendo .git/config e HEAD direto do filesystem, com cache TTL de 1 minuto — `packages/daemon/src/git.ts` · `getGitInfoCached`
✓ Hooks escrevem arquivos de sinal em ~/.claude/session-signals para marcar início de turno, pedido de aprovação, fim e encerramento de sessão — `packages/daemon/scripts/setup-hooks.sh` · `SIGNALS_DIR`
✓ UI em React/TanStack Router mostra quadro de sessões com filtros por hora e status, dados vindos do stream com hook de sessões e banco local — `packages/ui/src/routes/index.tsx` · `useSessions`
✓ Há teste unitário do rastreamento de sessões no daemon — `packages/daemon/src/tracking.test.ts` · `tracking`

### microsoft/sarif-tutorials — descartar

- Código: 53 arquivos, 0 KB; linguagens: py 2 arq., js 1 arq.; licença detectada: LICENSE: Attribution 4.0 International  (modelo: CC-BY-4.0 (Attribution 4.0 International))
- Serve ao zylos: nada
- Já no plano: não

✓ Apenas 2 arquivos Python e 1 JavaScript, todos exemplos didáticos de código analisado (alvo do SARIF, não ferramenta) — `samples/3-Beyond-basics/bad-eval.py` · `bad-eval`
✓ Glossário e recursos de referência do formato SARIF, sem implementação — `docs/Glossary.md` · `Glossary`
✗ Repositório composto quase inteiramente por documentos Markdown de tutorial (1-Introduction, 2-Basics, 3-Beyond-basics) — `docs/1-Introduction.md` · `1-Introduction`
✗ Amostras são arquivos de dados SARIF/JSON, não bibliotecas ou ferramentas — `samples/RuleMetadata.sarif` · `RuleMetadata`
✗ Exemplo JavaScript simples para ilustrar resultados SARIF — `samples/1-Introduction/simple-example.js` · `simple-example`
✗ Licença de documentação CC-BY 4.0 separada de licença de código — `LICENSE-CODE` · `LICENSE-CODE`

### microsoft/vcpkg — descartar

- Código: 14690 arquivos, 7 KB; linguagens: cpp 83 arq., c 59 arq., ps1 34 arq., h 24 arq., sh 13 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Testes de fumaça por pacote são programas C++ que constroem o cliente do SDK e validam parsing XML e base64 — `scripts/test_ports/vcpkg-ci-alibabacloud-oss-cpp-sdk-v2/project/main.cpp` · `ClientConfiguration`
✓ Teste de porta que verifica coleções de recursos embutidos em tempo de compilação com LOAD_RESOURCE_COLLECTION — `scripts/test_ports/vcpkg-ci-ankurvdev-embedresource/project/main.cpp` · `LOAD_RESOURCE_COLLECTION`
✓ Teste de porta BLAS chamando dgemm_ via interface Fortran — `scripts/test_ports/vcpkg-ci-blas/project/main.c` · `dgemm_`
✓ Teste de porta box2d só imprime a versão e cria um mundo padrão — `scripts/test_ports/vcpkg-ci-box2d/project/main.c` · `b2GetVersion`
✓ Habilidades de agente para revisar PRs do vcpkg são apenas arquivos Markdown de instruções, não código executável — `.github/skills/review-vcpkg-pr/SKILL.md` · `review-vcpkg-pr`
✗ A base do repositório é um catálogo de portas de pacotes: cada pasta tem portfile.cmake, vcpkg.json e patches de correção — `ports/abseil/portfile.cmake` · `ports/abseil/vcpkg.json`
✗ Automação de CI em PowerShell para fechar PRs inativos — `.github/scripts/close-inactive-prs.ps1` · `close-inactive-prs.ps1`

### miolini/autoresearch-macos — descartar

- Código: 11 arquivos, 44 KB; linguagens: py 2 arq.; licença detectada: sem arquivo de licença (modelo: sem licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Exige macOS com Metal/MPS e aborta em outra plataforma — `train.py` · `verify_macos_env`
✓ Baixa shards parquet do Hugging Face e treina tokenizer BPE com rustbpe/tiktoken — `prepare.py` · `train_tokenizer`
✓ Dataloader com empacotamento best-fit de documentos alinhados a BOS, sem padding — `prepare.py` · `make_dataloader`
✓ Implementa GPT com GQA, RoPE, value embeddings com gate por cabeça e janela deslizante SSSL — `train.py` · `CausalSelfAttention`
✓ Padrão de janelas por camada derivado de window_pattern — `train.py` · `_compute_window_sizes`
✓ Otimizador AdamW com LRs distintos por grupo de parâmetros escalados por 1/sqrt(dmodel/768) — `train.py` · `setup_optimizer`
✗ Sem arquivo de licença no repositório — `README.md`

### mm2/little-cms — descartar

- Código: 338 arquivos, 230 KB; linguagens: c 68 arq., h 13 arq., sh 2 arq., cpp 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa cópia/conversão de canal alfa entre formatos 8/16/float/half/double com tabela de funções formatter — `src/cmsalpha.c` · `_cmsGetFormatterAlpha`
✓ Implementa o modelo de aparência de cor CIECAM02 com structs próprias e funções de adaptação cromática — `src/cmscam02.c` · `cmsCIECAM02Init`
✓ Parser completo de arquivos IT8.7/CGATS e cubos .cube com máquina de estados de símbolos e subalocador de memória — `src/cmscgats.c` · `cmsIT8`
✓ Implementa intenções ICC (perceptual, colorimétrico, preservação de preto) como lista encadeada plugável — `src/cmscnvrt.c` · `DefaultICCintents`
✓ Camada de gerenciamento de memória substituível por plugin com teto de alocação (512MB/2GB) e subalocador — `src/cmserr.c` · `_cmsRegisterMemHandlerPlugin`
✓ Sistema de plugins de usuário documentado (plugin API) e fuzzers com corpus ICC — `include/lcms2_plugin.h` · `cmsPluginBase`

### mmastrac/linktime — descartar

- Código: 419 arquivos, 91 KB; linguagens: rs 47 arq., sh 17 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE em cada crate; sem licença raiz))
- Serve ao zylos: nada
- Já no plano: não

✓ Registro de construtores por link section com prioridade e guarda atômica contra corrida entre versões do crate — `ctor/src/lib.rs` · `run_constructors`
✓ Coleção tipada de destrutores em seção _DTOR0_FN para alvos sem .fini_array (UEFI) — `dtor/src/lib.rs` · `DESTRUCTORS`
✓ Crate de seções de linker tipadas (typed/mutable/movable/reference) com macros declarativas section!/in_section! — `link-section/src/lib.rs` · `TypedSection`
✓ Proc-macro gerador de macros para ctor/dtor/link_section/scattered_collect com funções de token como __HASH__ e __LOCATIONHASH__ — `linktime-proc-macro/src/lib.rs` · `generate`
✓ Fachada linktime que reexporta ctor/dtor/link-section com suporte a features — `linktime/src/lib.rs` · `ctor`
✓ Coleções 'espalhadas' montadas a partir de itens distribuídos em seções de linker (slice, map, set) — `scattered-collect/src/lib.rs` · `ScatteredSlice`
✓ Seleção de nomes de seção por plataforma (Windows .CRT$XCU, Apple __DATA,__mod_init_func, wasm etc.) — `dtor/src/lib.rs` · `ctor_link_section`

### mozilla/diversity — descartar

- Código: 72 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MPL-2.0 (modelo: MPL-2.0)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém apenas arquivos .md, .pdf, .png e um index.html de documentação; não há Cargo.toml, package.json nem qualquer código-fonte — `README.md` · `(nenhum símbolo — arquivo só de documentação)`
✗ Diretório de aplicação de código de conduta é inteiramente de modelos de comunicação e decisões (ban, níveis de reporte), sem lógica implementada — `code-of-conduct-enforcement/consequence-ladder.md` · `(sem símbolos — documento de texto)`
✗ 'Ferramenta' de avaliação de conduta é uma rubrica em Markdown, não software — `evaluation_tools/coc-assessment-tool/how-to-use.md` · `(sem símbolos — documento de texto)`
✗ 'Curriculum' e 'community-health' são material de pesquisa/educação (perguntas de pesquisa, metas curriculares) — `community-health/research/questions/leadership.md` · `(sem símbolos — documento de texto)`
✗ Pesquisas de métricas de dados são formulários de enquete em Markdown — `data-metrics/surveys/en/gender-identity.md` · `(sem símbolos — documento de texto)`
✗ Único arquivo web é um docs/index.html estático de documentação, sem aplicação — `docs/index.html` · `(sem símbolos identificáveis no trecho — HTML de docs)`
✗ Templates de investigação e agendas de grupo de trabalho, sem automação — `code-of-conduct-enforcement/investigation/working-group/decision.md` · `(sem símbolos — documento de texto)`

### mrpuls/local-ci — descartar

- Código: 204 arquivos, 38 KB; linguagens: go 58 arq., ts 25 arq., vue 21 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada diretamente: é CI local em Go com Docker, enquanto o zylos planeja executores sem Docker (F17) e cockpit em Leptos; só a ideia de servidor loopback + SPA embutida + SQLite de histórico de execuções já está coberta pelo F18/F23.
- Já no plano: não

✓ Motor executa pipelines com jobs Docker, criando cliente Docker e executor por execução — `internal/engine/engine.go` · `runPipeline`
✓ Servidor HTTP em loopback com API JSON, SSE e token bearer constante — `internal/server/server.go` · `Handler`
✓ CLI cobra com modos sequencial/paralelo e watch mode — `cmd/local-ci/cli/cli.go` · `newRunCmd`
✓ Config YAML estilo GitLab CI com matrix, services, artifacts, extends e include — `internal/config/config.go` · `JobConfig`
✓ Arquiva workspace como tar respeitando .gitignore para enviar ao container — `internal/archive/archive_fs.go` · `CreateFSTar`
✓ Histórico de execuções persistido em SQLite com WAL — `internal/server/server.go` · `handleSystem`
✗ UI web Vue embutida no binário e servida pelo backend Go (SPA para shell Tauri) — `internal/web/embed.go` · `SetUI`

### mystor/synstructure — descartar

- Código: 14 arquivos, 92 KB; linguagens: rs 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Fornece o tipo Structure e helpers para percorrer variantes de enums/structs em derives, gerando match com bindings por campo — `src/lib.rs` · `Structure`
✓ Gera o padrão de binding de cada campo (ref, ref mut etc.) como TokenStream — `src/lib.rs` · `BindingInfo`
✓ Macro para declarar wrappers de custom derive que parseiam a entrada e chamam a função do usuário com a Structure — `src/macros.rs` · `decl_derive`
✓ Macro para declarar wrappers de atributos procedurais — `src/macros.rs` · `decl_attribute`
✓ Macro de teste que verifica se a expansão do derive corresponde ao token stream esperado — `src/macros.rs` · `test_derive`
✓ Controla como bounds genéricos são adicionados aos campos e genéricos — `src/lib.rs` · `AddBounds`
✓ Suite de testes que valida o derive gerado com structs unitárias e genéricas — `test_suite/test.rs` · `Test`

### n1t0/unicode-normalization — descartar

- Código: 23 arquivos, 32 KB; linguagens: rs 12 arq., py 1 arq.; licença detectada: sem arquivo de licença (modelo: Dual Apache-2.0 / MIT (LICENSE-APACHE e LICENSE-MIT presentes), Copyright The Rust Project Developers)
- Serve ao zylos: Nada diretamente: é infraestrutura de texto padrão que já existe no ecossistema Rust; se necessário, usar como dependência do crates.io (ex.: sanitização de nomes de arquivo ou chaves no RAG), não como código a assimilar ou referência de arquitetura.
- Já no plano: não

✓ Implementa as formas de normalização NFD/NFKD/NFC/NFKC como trait de iterador sobre str — `src/lib.rs` · `UnicodeNormalization`
✓ Decomposição canônica e compatível com buffering em SmallVec e ordenação por classe de combinação — `src/decompose.rs` · `Decompositions`
✓ Composição de pares de caracteres, incluindo regras de Hangul (sílabas LV/LVT) — `src/normalize.rs` · `compose`
✓ Recomposição canônica/compatível com máquina de estados Composing/Purging/Finished — `src/recompose.rs` · `Recompositions`
✓ Verificação rápida de normalização sem alocação, com resposta Yes/No/Maybe, incluindo variante stream-safe — `src/quick_check.rs` · `is_nfc_quick`
✓ Busca de propriedades Unicode via minimal perfect hashing empacotado em u32 — `src/perfect_hash.rs` · `mph_lookup`
✓ Benchmarks de desempenho incluídos no crate — `benches/bench.rs` · `bench`
✗ Testes de conformidade com dados de normalização do Unicode — `tests/data/normalization_tests.rs` · `normalization_tests`

### ncbi/sra-tools — descartar

- Código: 3759 arquivos, 105 KB; linguagens: h 600 arq., c 410 arq., hpp 394 arq., cpp 184 arq., java 62 arq.; licença detectada: LICENSE: CONTENTS  (modelo: Domínio público (United States Government Work / Public Domain Notice do NCBI; LICENSE: CONTENTS))
- Serve ao zylos: nada
- Já no plano: não

✓ CLI genérica multiplataforma: wrapper por SO (Linux/Mac/Windows, inclusive wmain/wide API) que estabelece sinais e logging e invoca um KMain independente de plataforma — `libs/inc/kapp/main.h` · `MAIN_DECL`
✓ Ponto de entrada do aplicativo inicializa/encerra a infraestrutura VDB e reporta códigos de erro não lidos em modo debug — `libs/kapp/main.c` · `KMane`
✓ Escritor/leitor de índice em arquivo com busca binária/linear por chave para achar offset mais próximo (usado pelo fasterq-dump) — `tools/external/fasterq-dump/index.c` · `get_nearest_offset`
✓ Framework de dumpers de SRA com fábrica de splitters e formato plugável (gzip/bzip2, split_files) — `tools/external/sra-dump/core.h` · `SRADumperFmt`
✓ Filtragem de leituras por READ_FILTER (pass/reject/criteria/redacted) com validador de máximo de reads — `tools/external/sra-dump/core.c` · `ReadFilterSplitter_GetKeySet`
✓ Ferramenta sra-info com parser de opções e formatadores csv/xml/json/tab — `tools/external/sra-info/main.cpp` · `GetPositiveNumber`
✓ Downloader ascp multiplataforma (caminhos por SO: linux/win/mac/bsd) — `libs/ascp/ascp.c` · `ascp`
✓ Build CMake/Makefile com Dockerfiles para alpine/ubuntu/amazonlinux e script de instalação — `build/install.sh` · `install`

### nf-core/atacseq — descartar

- Código: 228 arquivos, 38 KB; linguagens: py 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline Nextflow de análise ATAC-seq com processos locais e módulos nf-core para alinhamento (bwa/bowtie2/chromap/star) e chamada de picos com MACS2 — `workflows/atacseq.nf` · `WorkflowAtacseq`
✓ Script Python que remove reads órfãs de BAM pareado iterando com pysam — `bin/bampe_rm_orphan.py` · `bampe_rm_orphan`
✓ Validador/reformatador de samplesheet CSV que checa colunas, extensões .fastq.gz e replicatas — `bin/check_samplesheet.py` · `check_samplesheet`
✓ Agrega picos MACS2 por amostra com limiar mínimo de replicatas e saída compatível com UpSetR — `bin/macs2_merged_expand.py` · `macs2_merged_expand`
✓ Filtra cromossomos autossômicos de um arquivo FAI removendo mitocondrial/sexo/contigs aleatórios — `bin/get_autosomes.py` · `get_autosomes`
✓ Gera arquivo de sessão XML do IGV a partir de lista de arquivos e cores — `bin/igv_files_to_session.py` · `igv_files_to_session`
✓ Template que consolida arquivos versions.yml por processo em HTML para MultiQC — `modules/nf-core/custom/dumpsoftwareversions/templates/dumpsoftwareversions.py` · `_make_versions_html`

### noahshinn/reflexion — descartar

- Código: 434 arquivos, 40 KB; linguagens: py 55 arq., sh 20 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de reflexão pós-falha alimentando memória entre tentativas é conceitual e já coberta pelo plano (35.8 contexto/memória, 34.20 memória em camadas, 37.5 checkpoints); não há código Rust nem mecanismo novo a extrair.
- Já no plano: 35.8, 34.20, 37.5

✓ Laço de reflexão: após tentativa malsucedida, gera uma reflexão via LLM e a anexa à memória do ambiente para a próxima tentativa — `alfworld_runs/generate_reflections.py` · `update_memory`
✓ Histórico de interação agente-ambiente como lista rotulada de ações e observações, com detecção de ação repetida marcando esgotamento — `alfworld_runs/env_history.py` · `EnvironmentHistory`
✓ Estratégias de reflexão distintas (nenhuma, última tentativa, reflexão, ambas) selecionadas por enum — `hotpotqa_runs/agents.py` · `ReflexionStrategy`
✓ Agente ReAct com pensamento/ação/observação em scratchpad, halt por passos máximos ou token limit — `hotpotqa_runs/agents.py` · `ReactAgent`
✓ Executor de estratégias de autoaprimoramento para código com pass@k e iterações de correção — `programming_runs/main.py` · `strategy_factory`
✓ Loop de trials que retoma execução de logs anteriores e atualiza memória por ambiente — `alfworld_runs/main.py` · `main`
✓ Chamadas OpenAI com retry exponencial e tentativas com temperatura crescente — `alfworld_runs/utils.py` · `get_chat`
✗ Repositório majoritariamente composto de artefatos de execução (.joblib, logs de trials, notebooks), não biblioteca — `hotpotqa_runs/root/CoT/context/reflexion/cot_reflect_50_correct_dicts-8-trials.joblib` · `EnvironmentHistory`

### nugine/const-str — descartar

- Código: 64 arquivos, 47 KB; linguagens: rs 42 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Expande macros proc para formatar strings em tempo de compilação, parseando a string de formato em partes (literal, posicional, nomeada) com métodos Debug/Display/hex/binary — `crates/const-str-proc-macro/src/fmt.rs` · `parse_fmt_string`
✓ Macro proc que valida literal de regex em tempo de compilação, retornando erro de compilação se Regex::new falhar — `crates/const-str-proc-macro/src/lib.rs` · `verified_regex`
✓ Macro proc que assera em tempo de compilação que um literal casa com um padrão de regex — `crates/const-str-proc-macro/src/regex.rs` · `RegexAssertMatch`
✓ Macro proc que converte literal de string para casos (snake, kebab, camel etc.) via feature heck — `crates/const-str-proc-macro/src/case.rs` · `ConvertCase`
✓ Funções const puras sobre &[u8]: contains, starts_with, ends_with, strip_prefix, strip_suffix implementadas manualmente sem unsafe — `crates/const-str/src/bytes.rs` · `strip_prefix`
✓ Tabela Unicode compilada para decidir se um char é imprimível, em função const — `crates/const-str/src/printable.rs` · `is_printable`
✓ Macro proc que valida nomes de cabeçalho HTTP contra HeaderName (feature http) — `crates/const-str-proc-macro/src/lib.rs` · `verified_header_name`

### nvzqz/static-assertions-rs — descartar

- Código: 33 arquivos, 36 KB; linguagens: rs 14 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença MIT e Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE))
- Serve ao zylos: nada
- Já no plano: não

✓ Fornece macros para asserções em tempo de compilação sobre alinhamento de tipos (igual, diferente, menor, maior, menor-igual, maior-igual) usando `core::mem::align_of` dentro de um closure atribuído a uma constante. — `src/assert_align.rs` · `assert_align_eq`
✓ Permite verificar em tempo de compilação se um tipo implementa todos, alguns, ou nenhum de um conjunto de traits, com sintaxe de expressão booleana combinando traits com `!`, `&` e `\|`. — `src/assert_impl.rs` · `assert_impl`
✓ Valida a segurança de objeto (object-safety) de traits atribuindo referências nulas tipadas, para garantir que a trait continue suportando dynamic dispatch. — `src/assert_obj_safe.rs` · `assert_obj_safe`
✓ Compara tamanhos de tipos em tempo de compilação via `transmute` impossível de compilar se os tamanhos divergirem, com variantes para valores e ponteiros. — `src/assert_size.rs` · `assert_size_eq`
✓ Expõe asserções sobre campos de structs e variantes de enums via pattern matching em closures constantes. — `src/assert_fields.rs` · `assert_fields`
✓ Verifica se uma configuração `cfg` está ativa, emitindo `compile_error!` com mensagem customizável caso contrário. — `src/assert_cfg.rs` · `assert_cfg`
✓ Expõe booleans em nível de tipo (`True`/`False`) através de um módulo público marcado como interno da crate. — `src/lib.rs` · `_bool`

### ocherry341/tmux-cc-state — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém um único arquivo, README.md, sem nenhum arquivo de código — `README.md` · `nenhum símbolo de código existe no repositório`
✗ O resumo indica 'Linguagens (bytes de código): nenhuma', ou seja, não há código em nenhuma linguagem — `README.md` · `nenhum símbolo de código existe no repositório`
✗ Não há arquivo de licença no repositório — `README.md` · `nenhum símbolo de código existe no repositório`

### onmyway133/blog — descartar

- Código: 36 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório não contém nenhum arquivo de código (0 bytes de código, nenhuma linguagem detectada) — `README.md` · `não há símbolos de código no resumo`
✗ A árvore é composta majoritariamente de imagens de artigos sobre SwiftUI/UIKit (scrollview modifiers, SF Symbols, UICollectionView diff) — `images/scrollview-modifiers/carousel.gif` · `não aplicável — arquivo de imagem`
✗ Imagens de posts sobre agentes/Xcode incluem apenas captura de tela de configuração MCP, sem implementação — `images/xcode-27-agent-tools/mcp-setting.png` · `não aplicável — arquivo de imagem`
✗ Conteúdo de blog pessoal sem estrutura de projeto Rust ou qualquer mecanismo reaproveitável — `.github/FUNDING.yml` · `não aplicável — configuração de patrocínio`

### oreparaz/dudect — descartar

- Código: 36 arquivos, 16 KB; linguagens: h 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT (com cabeçalho de domínio público/unlicense no dudect.h))
- Serve ao zylos: nada
- Já no plano: não

✓ Framework de teste de vazamento temporal: mede execução com diferentes entradas e aplica t-test de Welch (online, método de Welford) para detectar código não constante no tempo — `src/dudect.h` · `ttest_ctx_t`
✓ API pública em três fases: inicializa contexto, roda medições e libera; retorna DUDECT_LEAKAGE_FOUND ou DUDECT_NO_LEAKAGE_EVIDENCE_YET — `src/dudect.h` · `dudect_state_t`
✓ Mede ciclos de CPU com RDTSC precedido de mfence para serializar memória antes da leitura do contador — `src/dudect.h` · `cpucycles`
✓ Descarta medições com tempo negativo (overflow do contador) e testa percentis recortados além do teste bruto de primeira ordem — `src/dudect.h` · `update_statistics`
✓ Teste de segunda ordem com produto centrado só após mais de 10000 medições — `src/dudect.h` · `max_test`
✓ Suíte de teste end-to-end que valida binários compilados: alguns devem vazar (AES-O2, donnabad) e outros não (donna, bitsliced, simple-O2) — `test.py` · `check`
✓ Aleatoriedade lida de /dev/urandom com blocos de até 1 MB e retry em leitura parcial — `src/dudect.h` · `randombytes`

### ossobuffo/jura — descartar

- Código: 57 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: SIL Open Font License 1.1 (OFL.txt))
- Serve ao zylos: nada
- Já no plano: não

✓ Fonte editável no formato Glyphs, não há projeto Rust/Cargo — `sources/Jura.glyphs` · `Jura`
✓ Arquivos de desenho originais FontForge (.sfd), confirmado que é arte de design tipográfico — `orig/JuraBook.sfd` · `JuraBook`
✓ Site specimen estático (HTML/CSS) para demonstrar a fonte — `webspecimen/index.html` · `jurafonts.css`
✓ Licença OFL (SIL Open Font License), típica de fontes — `OFL.txt` · `OFL`
✗ Repositório de fonte: fontes binárias OTF, TTF, variável e webfonts, nenhum arquivo de código executável — `fonts/variable/Jura[wght].ttf` · `Jura[wght]`
✗ CI apenas para build/empacotamento da fonte — `.github/workflows/build.yaml` · `build.yaml`

### paholg/typenum — descartar

- Código: 36 arquivos, 84 KB; linguagens: rs 18 arq.; licença detectada: LICENSE: MIT OR Apache-2.0 (modelo: MIT OR Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Fornece números avaliados em tempo de compilação dependendo só de libcore, com traits de operadores em nível de tipo — `src/lib.rs` · `Integer`
✓ Define bits em nível de tipo com operadores bit a bit implementados via traits — `src/bit.rs` · `B1`
✓ Implementa inteiros com sinal em nível de tipo como PInt/NInt/Z0 com aritmética via traits privados — `src/int.rs` · `PrivateIntegerAdd`
✓ Gera código fonte (constantes, operadores, testes) via crate generate gravado em src/gen e tests/ — `generate/src/main.rs` · `gen_uint`
✓ Oferece arrays em nível de tipo com operações add/sub/mul/div via traits — `src/array.rs` · `TArr`
✓ Expõe aliases ergonômicos para os operadores de tipo (Sum, Prod, Compare etc.) — `src/operator_aliases.rs` · `Sum`
✓ Mapeamentos para const generics estáveis como feature opcional — `src/gen/generic_const_mappings.rs` · `Const`

### papercups-io/papercups — descartar

- Código: 691 arquivos, 30 KB; linguagens: ex 247 arq., exs 100 arq., sh 8 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Roteador Phoenix expõe CRUD de conversas, mensagens, clientes e webhooks de Slack/Twilio/GitHub/SES — plataforma SaaS de chat de suporte, não agente de IA — `lib/chat_api_web/router.ex` · `ChatApiWeb.Router`
✓ Contexto de contas gerencia planos de assinatura e limite de usuários por plano (starter/lite/team), lógica de SaaS de cobrança — `lib/chat_api/accounts.ex` · `has_reached_user_capacity?`
✓ Geração de chaves de API pessoais com Phoenix.Token para autenticação da API — `lib/chat_api/api_keys.ex` · `generate_random_token`
✓ Pipeline de API usa autenticação por token com plug próprio e exigência de usuário autenticado — `lib/chat_api_web/router.ex` · `APIAuthPlug`
✓ Configuração de produção trata SSL do banco, endpoint HTTPS e integrações de S3/Stripe/Sentry — infra de deploy Heroku/Docker, nada de execução de agentes — `config/runtime.exs` · `ChatApi.Repo`
✓ Frontend React é painel de conversas de suporte com widget embutível, sem cockpit de agentes nem rastro de execução — `assets/src/components/conversations/ConversationsDashboard.tsx` · `ConversationsDashboard`
✓ Script AWS Lambda em Node apenas encaminha e-mails recebidos via SES para um webhook do próprio backend — `scripts/lambdas/send-email-to-webhook/index.js` · `handler`

### petermr/pygetpapers — descartar

- Código: 183 arquivos, 66 KB; linguagens: py 14 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Orquestra consultas a APIs de repositórios acadêmicos (arXiv, CrossRef, Europe PMC, bioRxiv, Rxivist) carregando endpoints de um config.ini — `pygetpapers/pygetpapers.py` · `ApiPlugger`
✓ Interface abstrata com noexecute, update e apipaperdownload que cada repositório implementa — `pygetpapers/repositoryinterface.py` · `RepositoryInterface`
✓ Baixa PDFs de artigos arXiv e grava metadados em JSON por DOI/entry_id — `pygetpapers/repository/arxiv.py` · `Arxiv`
✓ Consulta CrossRef via wrapper habanero com paginação por cursor e atualização incremental de corpus — `pygetpapers/repository/crossref.py` · `CrossRef`
✓ Utilitários gerais de download: escrever XML/JSON/CSV/HTML, checar condições de download já feitas e baixar suplementares — `pygetpapers/download_tools.py` · `DownloadTools`
✓ Exceção simples do pacote usada nos erros de consulta — `pygetpapers/pgexceptions.py` · `PygetpapersError`
✓ Empacotamento PyPI com entry point de console e dependências pandas/lxml/requests, sem qualquer componente de agente — `setup.py` · `main`
✗ Muito do repositório é dado de saída (corpus openalex, PDFs, resultados eupmc) e caches .pyc, não código — `2024_06_03_03_14_46/openalex-results.json` · `openalex-results`

### pimzino/claude-code-spec-workflow — descartar

- Código: 168 arquivos, 69 KB; linguagens: ts 39 arq., js 8 arq., rs 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: a ideia de especificação por fases com aprovação (requirements/design/tasks) já está coberta pelas fases de governança e aprovação do zylos (F14/F15) e pelos itens 37.2/37.3. O dashboard e o túnel são concorrentes do cockpit e não trazem mecanismo novo em Rust.
- Já no plano: F14, F15, 37.2, 37.3, 37.4 (aproximação); cockpit já coberto por F23

✓ CLI em TypeScript com comandos setup, test e generate-task-commands que lê .claude/specs/<spec>/tasks.md e gera comandos por tarefa — `src/cli.ts` · `parseTasksFromMarkdown`
✓ Auto-update via npm que executa npm install -g do próprio pacote — `src/auto-update.ts` · `performAutoUpdate`
✓ Dashboard multi-projeto com servidor WebSocket e opções de túnel (ngrok/cloudflare) e senha — `src/dashboard/cli.ts` · `MultiProjectDashboardServer`
✓ Túnel com provedores Cloudflare e Ngrok, controle de acesso e rastreio de uso exportados como API — `src/dashboard/tunnel/index.ts` · `AccessController`
✓ Shell Tauri mínimo que só configura logging e roda o builder padrão, sem lógica própria — `src-tauri/src/lib.rs` · `run`
✓ Comando spec-create embutido como string Markdown que orquestra fases requirements→design→tasks com aprovação explícita do usuário — `src/commands.ts` · `getSpecCreateCommand`
✓ Testes de provedores de túnel e parser do dashboard em Jest — `tests/tunnel-manager.test.ts` · `tunnel`
✓ Índice de tipos do cliente do dashboard com reexportes de Project, Task, Bug e mensagens WebSocket — `src/dashboard/client/types/index.ts` · `WebSocketMessage`

### platformdirs/platformdirs — descartar

- Código: 62 arquivos, 112 KB; linguagens: py 14 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é Python, e o zylos já define sua própria resolução de diretório de dados (item 18.1, ZYLOS_DADOS). Como referência, o único detalhe aproveitável é a validação de dono/permissões de diretórios runtime estilo XDG (criar com 0o700 e rejeitar diretórios graváveis por outros), que reforça o 18.1/16.4 mas não justifica trazer o código.
- Já no plano: não

✓ Resolve automaticamente a implementação por plataforma (Android, Windows, macOS, iOS, Unix) exportando a classe correta como PlatformDirs — `src/platformdirs/__init__.py` · `_is_android_app`
✓ API abstrata define todas as propriedades de diretórios (dados, config, cache, estado, log, mídia) com variantes Path e criação opcional com ensure_exists — `src/platformdirs/api.py` · `PlatformDirsABC`
✓ Mixin XDG lê XDG_DATA_HOME, XDG_CONFIG_HOME, XDG_STATE_HOME, XDG_RUNTIME_DIR etc. com validação e fallback para o padrão da plataforma — `src/platformdirs/_xdg.py` · `XDGMixin`
✓ Valida caminhos POSIX antes de criar diretórios: verifica dono (uid), bits de escrita para outros, symlinks e sticky bit, levando PermissionError em diretório não confiável — `src/platformdirs/_paths.py` · `create_checked_directories`
✓ Valida o XDG_RUNTIME_DIR (modo 0o700, dono, não-symlink) e avisa uma única vez ao fazer fallback — `src/platformdirs/_runtime.py` · `runtime_dir_problem`
✓ Descobre a pasta privada do app Android via jnius (PythonActivity/PythonService) e regex sobre sys.path, cobrindo storage adotado em /mnt/expand — `src/platformdirs/_android.py` · `android_folder`
✓ Implementação Android mapeia dados/config/cache para /data/user/<uid>/<pacote> e mídia para /storage/emulated/<uid> — `src/platformdirs/android.py` · `Android`
✓ CLI de diagnóstico imprime todos os diretórios resolvidos, tolerando PermissionError/RuntimeError por propriedade — `src/platformdirs/__main__.py` · `main`

### pseitz/lz4_flex — descartar

- Código: 65 arquivos, 34 KB; linguagens: rs 25 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada como mecanismo a assimilar; no máximo dependência opcional para comprimir rastros, evidências ou backups locais (ex.: item 18.4 de backup).
- Já no plano: não

✓ Implementação pura em Rust dos formatos de bloco e frame LZ4, com recursos safe-encode/safe-decode que eliminam unsafe (forbid(unsafe_code)) e suporte a no_std — `src/lib.rs` · `FrameEncoder`
✓ Formato de bloco com erros tipados de descompressão e funções com tamanho precedido de 4 bytes little-endian — `src/block/mod.rs` · `decompress_size_prepended`
✓ Decodificador/ codificador de streaming que implementa io::Read/io::Write para o formato de frame LZ4 — `src/frame/mod.rs` · `FrameDecoder`
✓ Cópia otimizada de fatos pequenas com truque de dupla cópia e fallback para memcpy, em variantes safe e unsafe — `src/fastcpy.rs` · `slice_copy`
✓ CLI de compressão/decompressão de arquivos com sobrescrita confirmada e rastreio de bytes escritos — `lz4_bin/src/main.rs` · `TrackWriteSize`
✓ Testes sob Miri para descompressão com dados aleatórios e dicionário, incluindo variante com dicionário — `miri_tests/src/main.rs` · `decompress_size_prepended_with_dict`
✓ Suite de benchmarks sobre corpora reais (dickens, reymont, hdfs, xml) medindo Mb/s de compressão e descompressão — `benchmarks/src/main.rs` · `bench_compression`
✗ Verificação de descompressão resistente a entrada corrompida via alvos de fuzz dedicados (corrupt block/frame, roundtrip, sem vazamento de saída) — `fuzz/fuzz_targets/fuzz_decomp_corrupt_block.rs` · `fuzz_decomp_corrupt_block`

### pubnub/react-chat-components — descartar

- Código: 344 arquivos, 2 KB; linguagens: ts 54 arq., tsx 50 arq., js 26 arq., cjs 1 arq., jsx 1 arq.; licença detectada: sem arquivo de licença (modelo: Sem arquivo de licença na raiz; LICENSE existe apenas dentro de packages/react e packages/react-native)
- Serve ao zylos: nada
- Já no plano: não (a área de UI de chat é coberta internamente pelo F23, itens 23.1-23.9, com cockpit Leptos próprio; chat do coordenador em 31.7)

✓ O pacote comum exporta um conjunto de componentes de chat compartilhados (lista de canais, member-list, message-input, message-list, typing-indicator, chat) — `packages/common/src/index.ts` · `message-list`
✓ O núcleo comum é um conjunto de hooks React: mensagens, presença, inscrição, usuários, canais, membros e memberships — `packages/common/src/hooks/index.ts` · `use-presence`
✓ O pacote comum também exporta um módulo de state-atoms, indicando gerenciamento de estado por átomos (estilo jotai) — `packages/common/src/index.ts` · `state-atoms`
✓ A versão React apenas reexporta o pacote comum @pubnub/common-chat-components e adiciona os componentes próprios das mesmas categorias — `packages/react/src/index.ts` · `channel-list`
✓ Existe uma versão React Native com a mesma estrutura de componentes (chat, member-list, message-input, typing-indicator) — `packages/react-native/src/index.ts` · `typing-indicator`
✓ O componente Chat é um agregador de alto nível no pacote comum, ao lado de helpers e tipos — `packages/common/src/index.ts` · `chat`
✗ Há testes de hooks no pacote comum e testes de componentes nos pacotes react/react-native, mas nenhum mecanismo de agente, gateway ou execução — `packages/common/test/use-user.test.tsx` · `use-user`

### pypa/setuptools — descartar

- Código: 564 arquivos, 53 KB; linguagens: py 237 arq., c 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Define a classe base Command com ciclo initialize_options/finalize_options/run para subcomandos de build — `setuptools/_distutils/cmd.py` · `Command`
✓ Implementa a função setup() que cria a Distribution, parseia configs e linha de comando e roda os comandos — `setuptools/_distutils/core.py` · `setup`
✓ Shim que injeta um meta path finder para substituir o distutils da stdlib pela cópia local — `_distutils_hack/__init__.py` · `DistutilsMetaFinder`
✓ Launcher em C para Windows que espawna o Python via CreateProcessA e repassa Ctrl+C ao filho — `launcher.c` · `create_and_wait_for_subprocess`
✓ Comando de instalação customizado que instala um .pth para dar precedência ao distutils local — `setup.py` · `install_with_pth`
✓ Compiladores C multiplataforma (MSVC, Unix, Cygwin, z/OS) do distutils embutido — `setuptools/_distutils/compilers/C/msvc.py` · `msvc`
✓ Vendoring de dependências (wheel, platformdirs, importlib_metadata) dentro do pacote — `setuptools/_vendor/wheel/__main__.py` · `main`

### python-pillow/pillow — descartar

- Código: 1818 arquivos, 284 KB; linguagens: py 122 arq., c 86 arq., h 27 arq., sh 15 arq., ps1 1 arq.; licença detectada: LICENSE: The Python Imaging Library (PIL) is  (modelo: Licença MIT-CMU (historicamente PIL/HPS; LICENSE: The Python Imaging Library))
- Serve ao zylos: nada
- Já no plano: não

✓ Codec AVIF em C com encoder/decoder expostos via extensão CPython, incluindo conversão de orientação EXIF para caixas irot/imir — `src/_avif.c` · `exif_orientation_to_irot_imir`
✓ Núcleo de imagens em C com tipos Python (Imaging, Font, Draw) e manipulação de buffers — `src/_imaging.c` · `PyImagingNew`
✓ Integração de gerenciamento de cor ICC via littleCMS com transformações entre perfis — `src/_imagingcms.c` · `cms_profile_open`
✓ Driver de fontes FreeType com suporte a layout de texto via libraqm e fallback — `src/_imagingft.c` · `text_layout_raqm`
✓ Operações matemáticas por pixel (unárias e binárias) implementadas em C com macros e expostas via capsules — `src/_imagingmath.c` · `install_binary`
✓ Morfologia binária com LUT de 512 entradas aplicada a imagens — `src/_imagingmorph.c` · `apply`
✗ Extensa suíte de imagens de teste cobrindo formatos AVIF, APNG, DDS, BMP e casos de falha (OOM, fuzz) — `Tests/images/apng/sequence_reorder.png` · `Image`

### r-efi/r-efi — descartar

- Código: 76 arquivos, 124 KB; linguagens: rs 64 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório ( AUTHORS presente, LICENSE ausente ))
- Serve ao zylos: nada
- Já no plano: não

✓ O crate é apenas transposição de tipos e constantes da especificação UEFI para Rust, com abstrações seguras explicitamente fora de escopo — `src/lib.rs` · `efi`
✓ Define o ambiente base UEFI: tipos primitivos, checagem de arquitetura alvo e a convenção de chamada efiapi — `src/base.rs` · `eficall_abi`
✓ Define estruturas da tabela de sistema UEFI, incluindo tipos de memória, eventos e variáveis de firmware — `src/system.rs` · `Time`
✓ Define entradas da tabela de partição GUID com layout packed(1) verificado por teste de tamanho/alinhamento — `src/gpt.rs` · `PartitionEntry`
✓ Define bindings da infraestrutura de interface humana (HII), incluindo op-codes do formulário IFR — `src/hii.rs` · `GlyphInfo`
✓ Cobre dezenas de protocolos UEFI como módulos de definição (bloco, rede, sistema de arquivos etc.) — `src/protocols.rs` · `simple_file_system`
✓ Inclui exemplos freestanding de aplicações UEFI compiladas com no_std — `examples/freestanding.rs` · `efi_main`
✓ Reúne protocolos não oficiais por fabricante num namespace próprio — `src/vendor.rs` · `intel`

### rokicool/gsd-opencode — descartar

- Código: 1242 arquivos, 140 KB; linguagens: ts 87 arq., cjs 49 arq., js 32 arq., mjs 1 arq.; licença detectada: sem arquivo de licença (modelo: Sem arquivo de licença na raiz (o submódulo gsd-opencode/LICENSE é de outro pacote))
- Serve ao zylos: Nada de código: o valor está em prompts e fluxos de trabalho em Markdown específicos de OpenCode/Claude, com máquinas de estado em torno de arquivos .planning/. A ideia de verificação de fase e orçamento por passo já está coberta pelo plano do zylos.
- Já no plano: F37 (37.1–37.5, 37.12, 37.13), F30, F31, F34.11

✓ SDK TypeScript que executa planos de marco fase a fase, com orçamento por passo e reexecução de descoberta de fases após cada conclusão — `gsd-opencode/sdk/src/index.ts` · `GSD`
✓ CLI do SDK com comandos run/auto/init/query, transporte WebSocket e teto de custo --max-budget — `gsd-opencode/sdk/src/cli.ts` · `parseCliArgs`
✓ Registro de handlers de consulta com conjunto explícito de comandos que fazem escritas duráveis e emissão de eventos de mutação — `gsd-opencode/sdk/src/query/index.ts` · `createRegistry`
✓ Resolução de raiz de projeto multi-repositório via .planning/config.json com sub_repos e travas de plano removidas no exit — `gsd-opencode/get-shit-done/bin/lib/core.cjs` · `findProjectRoot`
✓ Gerenciador de distribuição com comandos install/list/repair/update/uninstall sobre manifesto INSTALLED_FILES.json — `gsd-opencode/bin/gsd.js` · `installCommand`
✓ Máquina de estados do ciclo de fase discussão→pesquisa→plano→execução→verificação→avanço — `gsd-opencode/sdk/src/index.ts` · `PhaseRunner`
✓ Biblioteca de instalação legada que só redireciona argumentos antigos para o CLI novo — `gsd-opencode/bin/gsd-install.js` · `isLegacyPattern`
✓ Duzentas e tantas funções de consulta migradas do gsd-tools.cjs, mas todas acopladas a Markdown .planning/ em disco — `gsd-opencode/sdk/src/query/index.ts` · `QUERY_MUTATION_COMMANDS`

### rrkkee015/frontend-fundamentals — descartar

- Código: 713 arquivos, 11 KB; linguagens: tsx 87 arq., ts 81 arq., vue 16 arq., js 11 arq., cjs 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ É um site de documentação VitePress com tema estendido e telemetria Amplitude, sem relação com agentes — `fundamentals/a11y/.vitepress/theme/index.ts` · `enhanceApp`
✓ App React de exemplo (today-i-learned) com rotas de timeline e posts, apenas demo didática — `fundamentals/today-i-learned/src/main.tsx` · `createBrowserRouter`
✓ Componentes Vue do tema de docs para alternar conteúdo entre React e Angular — `fundamentals/code-quality/.vitepress/theme/index.ts` · `FrameworkContent`
✓ Constantes e mensagens em coreano de um app demo, sem lógica de infraestrutura — `fundamentals/today-i-learned/src/constants/index.ts` · `APP_CONSTANTS`
✓ Página de tutorial de bundling com projeto-exemplo webpack trivial — `fundamentals/bundling/webpack-tutorial/example-project/main.js` · `showRandomEmoji`
✗ Plugin Claude Code é só markdown (skill, comando e agente de revisão de código frontend em texto) — `frontend-fundamentals-plugin/skills/coupling-react/SKILL.md` · `SKILL.md`
✗ Tarefas de eval do plugin são exemplos fixos de código ruim (coesa/acoplamento/legibilidade), não motor de avaliação — `frontend-fundamentals-plugin/eval/tasks/coupling/props-drilling.tsx` · `props-drilling.tsx`

### rust-lang/cc-rs — descartar

- Código: 121 arquivos, 266 KB; linguagens: rs 42 arq., c 12 arq., cpp 2 arq., h 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE))
- Serve ao zylos: nada direto ao produto: o zylos não compila C/C++ em build scripts. No máximo seria dependência transitiva de compilação se um crate nativo for adicionado, e os executores WASM/WSL do F17 não têm relação com este código.
- Já no plano: não

✓ Compila arquivos C/C++/assembly/CUDA em archive estático via script de build do Cargo, chamando o compilador da plataforma — `src/lib.rs` · `Build::new`
✓ Camada paralela de execução de comandos com abstração de reactor por SO (unix/windows/unsupported) — `src/parallel/reactor/mod.rs` · `mod unix`
✓ Crate find-msvc-tools localiza ferramentas MSVC via registro e COM, com API pública independente de #[cfg(windows)] — `find-msvc-tools/src/lib.rs` · `find_tools`
✓ Gerador dev que emite src/target/generated.rs com mapeamento de triples LLVM a partir de specs do rustc — `dev-tools/gen-target-info/src/main.rs` · `generate_target_mapping`
✓ Gerador de bindings windows-sys para o find-msvc-tools usando windows_bindgen e lista de DLLs — `dev-tools/gen-windows-sys-binding/src/lib.rs` · `generate_bindings`
✓ Teste de sanitizadores chamando código C compilado pelo cc para validar ODR e overflow em CI — `dev-tools/sanitizer-test/src/main.rs` · `read_heap`
✓ Teste WASI usa rusqlite em memória para validar que a toolchain compilada funciona em wasm — `dev-tools/wasi-test/src/main.rs` · `Connection::open_in_memory`

### rust-lang/cmake-rs — descartar

- Código: 14 arquivos, 47 KB; linguagens: rs 2 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 OU MIT (LICENSE-APACHE e LICENSE-MIT; sem arquivo de licença unificado detectado pelo resumo))
- Serve ao zylos: nada
- Já no plano: não

✓ Fornece um wrapper builder-style que invoca o comando cmake do sistema para compilar bibliotecas nativas como dependência de build do Cargo — `src/lib.rs` · `Config`
✓ Expõe uma função de conveniência de uma linha que cria um Config padrão e executa o build — `src/lib.rs` · `build`
✓ Traduz o perfil de compilação do Rust (PROFILE, OPT_LEVEL, DEBUG) em CMAKE_BUILD_TYPE (Debug, Release, RelWithDebInfo, MinSizeRel) — `src/lib.rs` · `get_profile`
✓ Permite definir gerador e toolset do CMake (flags -G e -T), incluindo alternar Clang/LLVM sob o gerador Visual Studio — `src/lib.rs` · `generator_toolset`
✓ Repassa flags -D, cflags/cxxflags/asmflags e argumentos extras de configure/build para o CMake — `src/lib.rs` · `define`
✓ Registra dependências nativas do Cargo atualizando CMAKE_PREFIX_PATH com DEP_XXX_ROOT — `src/lib.rs` · `register_dep`
✓ Controla flag /MT vs /MD para alvos MSVC e suporta PIC via cc::Build — `src/lib.rs` · `static_crt`
✓ Crate de teste que apenas valida a versão do zlib compilado via cmake — `test-crate/src/lib.rs` · `zlib_version`

### rust-lang/pkg-config-rs — descartar

- Código: 14 arquivos, 45 KB; linguagens: rs 1 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (arquivos LICENSE-APACHE e LICENSE-MIT presentes; o resumo marca 'sem arquivo de licença', mas a árvore mostra ambos))
- Serve ao zylos: nada
- Já no plano: não

✓ Expõe um builder `Config` que executa o utilitário `pkg-config` em build scripts e imprime metadados de link do Cargo no stdout — `src/lib.rs` · `Config`
✓ Retorna uma struct `Library` com libs, caminhos de link, frameworks Darwin, includes e defines parseados da saída do pkg-config — `src/lib.rs` · `Library`
✓ Enum de erros cobrindo variável `*_NO_PKG_CONFIG`, cross-compilation sem sysroot e falha do comando — `src/lib.rs` · `Error`
✓ Envolve `std::process::Command` para reconstruir a invocação em formato copiável via Display, com aspas para argumentos com espaços — `src/lib.rs` · `WrappedCommand`
✓ Função utilitária que cita argumentos contendo espaços na impressão do comando — `src/lib.rs` · `quote_if_needed`
✓ Suporta variáveis de ambiente por target para cross-compilation (PKG_CONFIG_PATH_x86_64-unknown-linux-gnu etc.) documentadas no cabeçalho do crate — `src/lib.rs` · `probe_library`
✗ Testes de integração usam arquivos .pc de fixture (escape, foo, framework, rpath) — `tests/test.rs` · `test.rs`

### rust-lang/regex — descartar

- Código: 456 arquivos, 211 KB; linguagens: rs 183 arq., sh 1 arq., c 1 arq., h 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT OU Apache-2.0 (arquivos LICENSE-APACHE e LICENSE-MIT presentes na árvore))
- Serve ao zylos: nada
- Já no plano: não

✓ Crate raiz fornece busca com garantia de pior caso O(m*n) e capturas com extração posicional via extract() — `src/lib.rs` · `Regex::captures_iter`
✓ Crate regex-automata expõe múltiplos motores (DFA completo, lazy DFA, one-pass, BoundedBacktracker, PikeVM) compostos por um motor meta — `regex-automata/src/lib.rs` · `meta::Regex`
✓ Parser de sintaxe regex separado, que produz AST e depois IR de alto nível (Hir) — `regex-syntax/src/lib.rs` · `hir::translate::Translator`
✓ Crate regex-test define formato de testes de regex em TOML com campos como haystack, bounds, matches e match-limit — `regex-test/lib.rs` · `RegexTests::load`
✓ CLI de desenvolvimento com subcomandos compile-test, debug, find e generate para inspecionar os motores — `regex-cli/cmd/mod.rs` · `compile_test::run`
✓ Variante leve do motor priorizando tamanho de binário, sem suporte pleno a Unicode — `regex-lite/src/lib.rs` · `Regex::replace_all`

### rust-lang/rustc-hash — descartar

- Código: 12 arquivos, 23 KB; linguagens: rs 3 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (LICENSE-APACHE e LICENSE-MIT na árvore))
- Serve ao zylos: Nada diretamente; no máximo usar rustc-hash como dependência comum para mapas internos rápidos, sem necessidade de assimilar código. Não é resistente a HashDoS (o próprio código diz que não se importa com DOS), então não serviria para entradas não confiáveis.
- Já no plano: não

✓ Implementa um hasher não criptográfico rápido via multiplicação por constante e rotação final de 26 bits — `src/lib.rs` · `FxHasher`
✓ Hash de bytes estilo wyhash com dois seeds e mixagem de produto 64x64->128 — `src/lib.rs` · `hash_bytes`
✓ Expõe aliases de HashMap/HashSet com o hasher Fx — `src/lib.rs` · `FxHashMap`
✓ Oferece BuildHasher com seed aleatório por thread via crate rand — `src/random_state.rs` · `FxRandomState`
✓ Oferece BuildHasher com seed fixo determinístico — `src/seeded_state.rs` · `FxSeededState`
✓ Crate no_std com recursos opcionais std, rand e nightly — `src/lib.rs` · `FxBuildHasher`

### rust-num/num-bigint — descartar

- Código: 70 arquivos, 78 KB; linguagens: rs 45 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença Apache-2.0 OU MIT (arquivos LICENSE-APACHE e LICENSE-MIT na árvore))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa inteiros grandes BigUint e BigInt como vetor de dígitos (u32 ou u64) com assinatura separada — `src/lib.rs` · `BigUint`
✓ Buffer interno de dígitos com otimização inline para um dígito e heap para o resto, com controle de capacidade — `src/big_digit.rs` · `BigDigits`
✓ Operaões aritméticas, de módulo e de raiz divididas em módulos por operação (divisão, multiplicação, potência, raízes) — `src/biguint/roots.rs` · `roots`
✓ Geração de inteiros grandes aleatórios com distribuições uniformes e por bits, atrás de features de versões do rand — `src/bigrand.rs` · `UniformBigUint`
✓ Testes de propriedade quickcheck exaustivos de comutatividade, associatividade e distributividade em crate separada — `ci/big_quickcheck/src/lib.rs` · `quickcheck_unsigned_add_commutative`
✓ Teste de compatibilidade de serialização com tokens fixos para garantir estabilidade do formato serde entre versões — `ci/big_serde/src/lib.rs` · `biguint_factorial_100`
✓ Implementações de serde, arbitrary e quickcheck como features opcionais do crate — `src/bigint.rs` · `BigInt`
✓ Implementação de Montogmery e NTT para multiplicação modular rápida — `src/biguint/monty.rs` · `monty`

### rust-num/num-complex — descartar

- Código: 16 arquivos, 118 KB; linguagens: rs 5 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE; o resumo diz 'sem arquivo de licença', mas a árvore mostra os dois))
- Serve ao zylos: nada
- Já no plano: não

✓ Define um número complexo genérico com campos públicos re/im e construtor const — `src/lib.rs` · `Complex`
✓ Fornece alias de tipos e helpers de criação para f32/f64 — `src/lib.rs` · `c64`
✓ Implementa funções com corte de ramo para exp, ln, sqrt e cbrt de complexos — `src/lib.rs` · `sqrt`
✓ Trait selado unificando operações de ponto flutuante entre escalares e complexos — `src/complex_float.rs` · `ComplexFloat`
✓ Conversões ToPrimitive/FromPrimitive/NumCast que retornam None quando im não é zero — `src/cast.rs` · `impl_to_primitive`
✓ Distribuição aleatória para complexos sob a feature rand — `src/crand.rs` · `ComplexDistribution`
✓ Exponenciação rápida por quadratura para expoentes inteiros de vários tamanhos — `src/pow.rs` · `pow_impl`
✓ Script de CI que testa no_std e cada feature isoladamente com MSRV 1.60 — `ci/test_full.sh` · `MSRV`

### rust-num/num-integer — descartar

- Código: 19 arquivos, 81 KB; linguagens: rs 6 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença Apache-2.0 / MIT (LICENSE-APACHE e LICENSE-MIT))
- Serve ao zylos: nada
- Já no plano: não

✓ Define a trait Integer com divisão/mod módulo piso, GCD, LCM e Bézout estendido — `src/lib.rs` · `Integer`
✓ Struct que carrega o resultado do GCD estendido com coeficientes de Bézout — `src/lib.rs` · `ExtendedGcd`
✓ Trait Average com média sem overflow via aritmética de bits (Hacker's Delight) — `src/average.rs` · `Average`
✓ Trait Roots com raiz n-ésima, quadrada e cúbica truncadas, incluindo Karatsuba sqrt para 128 bits — `src/roots.rs` · `Roots`
✓ Função karatsuba_sqrt com SqrtRem de 128 bits baseada em artigo do INRIA — `src/roots.rs` · `karatsuba_sqrt`
✓ Benchmarks comparando GCD atual contra algoritmo de Stein antigo — `benches/gcd.rs` · `GcdOld`
✗ CI roda testes em múltiplas versões do rustc a partir de 1.31, incluindo no_std — `ci/test_full.sh` · `test_full.sh`

### rust-num/num-traits — descartar

- Código: 32 arquivos, 150 KB; linguagens: rs 20 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença Apache-2.0 e MIT (arquivos LICENSE-APACHE e LICENSE-MIT))
- Serve ao zylos: Nada. É uma biblioteca de base matemática genérica; no máximo seria dependência transitiva de algum crate numérico, não fonte de mecanismo para o plano.
- Já no plano: não

✓ Define a trait central Num com from_str_radix e as traits NumOps/NumRef/NumAssign derivadas dos operadores aritméticos — `src/lib.rs` · `Num`
✓ Fornece conversões numéricas genéricas com verificação de faixa (to_i64, to_f64 etc. retornando Option) — `src/cast.rs` · `ToPrimitive`
✓ Define identidades aditiva e multiplicativa com constantes associadas ZERO e ONE — `src/identities.rs` · `ConstZero`
✓ Define a trait Bounded com min_value/max_value para primitivos, NonZero e Wrapping — `src/bounds.rs` · `Bounded`
✓ Define a trait FloatCore compatível com no_std (is_nan, floor, round, trunc, fract) — `src/float.rs` · `FloatCore`
✓ Define a trait PrimInt com operações bit a bit e de endianidade para inteiros primitivos — `src/int.rs` · `PrimInt`
✓ Crate no_std com MSRV 1.60, focada em matemática genérica, sem I/O, rede ou execução de código — `src/lib.rs` · `NumOps`

### rust-random/rand_core — descartar

- Código: 26 arquivos, 36 KB; linguagens: rs 6 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE na árvore))
- Serve ao zylos: Nada diretamente; no máximo seria dependência transitiva para geração de IDs aleatórios, mas o ecossistema já traz isso via getrandom/rand quando necessário. Não há mecanismo reaproveitável para gateway, agentes, sandbox, RAG ou MCP.
- Já no plano: não

✓ Define os traits centrais de RNG, incluindo TryRng com tipo de erro associado e o wrapper Rng para implementações infalíveis — `src/lib.rs` · `TryRng`
✓ Marca geradores criptograficamente seguros como trait marker sobre TryRng — `src/lib.rs` · `TryCryptoRng`
✓ Oferece struct com buffer de blocos que implementa next_word e fill_bytes sobre um Generator de palavras — `src/block.rs` · `BlockRng`
✓ Define trait de PRNG semeável com from_seed, seed_from_u64, from_rng, try_fork e função auxiliar pcg32 — `src/seedable_rng.rs` · `SeedableRng`
✓ Adapter que converte um TryRng falível em Rng infalível via panic — `src/unwrap_err.rs` · `UnwrapErr`
✓ Funções utilitárias para implementar TryRng, como conversão u64 via u32 e preenchimento de bytes little-endian — `src/utils.rs` · `fill_bytes_via_next_word`
✓ Trait selado de tipos de palavra (u32/u64) com conversões little-endian — `src/word.rs` · `Word`
✓ Crate no_std, sem dependências de rede, banco ou execução de agentes; escopo é apenas aleatoriedade — `Cargo.toml` · `rand_core`

### rustcrypto/asm-hashes — descartar

- Código: 48 arquivos, 6 KB; linguagens: rs 12 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz; subcrates têm LICENSE próprios (Apache/MIT do RustCrypto, mas não especificado no resumo))
- Serve ao zylos: nada
- Já no plano: não

✓ Expõe função segura compress que chama via FFI a implementação em assembly da compressão MD5 — `md5/src/lib.rs` · `compress`
✓ Expõe compress256 e compress512 para SHA-256/SHA-512 via link estático com símbolos C sha256_compress e sha512_compress — `sha2/src/lib.rs` · `compress256`
✓ Recusa compilar explicitamente em alvos Windows via compile_error, incompatível com a prioridade Windows-first do zylos — `sha1/src/lib.rs` · `compile_error`
✓ A lógica real está em arquivos .asm/.S externos (x64.S, x86.S, aarch64.S), fora do código Rust — `sha2/src/sha256_x64.S` · `sha256_compress`
✓ Benchmarks medem apenas a função de compressão com blocos fixos de 64 bytes — `sha2/benches/lib.rs` · `bench_compress256`
✓ Expõe wrapper de compressão Whirlpool sobre assembly x86/x86-64 — `whirlpool/src/lib.rs` · `whirlpool_compress`
✗ Crates são marcados como não destinados ao uso direto, sendo apenas backends da feature asm dos crates md5, sha-1, sha2 e whirlpool — `md5/src/lib.rs` · `md5_asm`

### rustcrypto/signatures — descartar

- Código: 232 arquivos, 78 KB; linguagens: rs 90 arq.; licença detectada: sem arquivo de licença (modelo: Sem arquivo de licença na raiz; os crates individuais trazem LICENSE-APACHE e LICENSE-MIT (dupla licença Apache-2.0/MIT))
- Serve ao zylos: Nada diretamente: são crates de primitivas criptográficas, não mecanismos de agente. Como dependência externa, o crate ed25519 (ou ml-dsa) poderia sustentar a assinatura Ed25519 do item 35.4, mas isso é escolha de biblioteca, não código a assimilar.
- Já no plano: 35.4 (assinatura Ed25519 de plugins/skills com anti-replay) já cobre o uso; 32.9/26.6 cobrem integridade e proveniência

✓ Implementa geração determinística do escalar efêmero k do algoritmo BIGN (STB 34.101.45) com cifra de bloco e checagem de faixa em tempo constante — `bign-genk/src/lib.rs` · `KGenerator`
✓ Fornece assinatura DSA com codificação DER (r/s não nulos) e tipos SigningKey/VerifyingKey — `dsa/src/lib.rs` · `Signature`
✓ Implementa assinatura ECDSA genérica sobre curvas, incluindo forma low-S e codificação DER/bytes — `ecdsa/src/lib.rs` · `normalize_s`
✓ Define o tipo de assinatura Ed25519 de 64 bytes com parse de componentes R e s, servindo de tipo canônico interoperável (ed25519-dalek, ring) — `ed25519/src/lib.rs` · `SignatureBytes`
✓ Implementa ML-DSA (FIPS 205) pós-quântico nos três conjuntos de parâmetros, com assinatura codificada/decodificada e teste de round-trip — `ml-dsa/src/lib.rs` · `MlDsa65`
✓ Implementa SLH-DSA com testes ACVP oficiais de FIPS 205 — `slh-dsa/tests/acvp_sig.rs` · `internalProjection`
✗ Implementa RFC 6979 (nonce determinístico para DSA/ECDSA) via HMAC-DRBG — `rfc6979/src/hmac_drbg.rs` · `hmac_drbg`

### monzphere/zabbix-module-builder — indisponível

repositório inexistente ou privado

### nextlevelbuilder/u — indisponível

repositório inexistente ou privado

### org/frontend — indisponível

repositório inexistente ou privado
