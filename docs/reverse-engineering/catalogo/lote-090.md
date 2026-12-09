# Catálogo — lote 090

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 1 · descartar 34 · indisponível 14 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [elizaos/eliza](https://github.com/elizaos/eliza) | garimpar | Código TypeScript real e testado de host de agentes com fila de aprovações, ações em dispositivo por famílias e execução remota em sandbox por digest, mas nada em Rust e pouco fora do que o plano já cobre. |
| 2 | [0xdea/semgrep-rules](https://github.com/0xdea/semgrep-rules) | descartar | Conjunto de regras Semgrep para C/C++ com fixtures de teste; nada reaproveitável para um projeto Rust de agentes de IA e o plano já cobre segurança com ferramentas próprias. |
| 3 | [3yluk/everything-claude-code](https://github.com/3yluk/everything-claude-code) | descartar | Coleção de Markdown e scripts shell de hooks/config para Claude Code, sem código Rust, sem biblioteca nem mecanismo auditável — é material de configuração/prompt, não componente reaproveitável. |
| 4 | [aaronherholdt/everything-claude-code](https://github.com/aaronherholdt/everything-claude-code) | descartar | Coleção de scripts shell de ganchos para Claude Code com arquivos .md de configuração/skills; nada em Rust ou mecanismo que o plano já não cubra melhor. |
| 5 | [actions/checkout](https://github.com/actions/checkout) | descartar | Action oficial do GitHub para clonar repositórios em CI (TypeScript/shell), sem mecanismo reaproveitável para os agentes Rust do zylos. |
| 6 | [adam-p/markdown-here](https://github.com/adam-p/markdown-here) | descartar | Extensão de navegador para renderizar Markdown em e-mails; nada de agentes, sandbox, MCP ou governança relevante ao zylos. |
| 7 | [afiqiqmal/claude-security-audit](https://github.com/afiqiqmal/claude-security-audit) | descartar | Não há código real além de um script de instalação shell: o repositório é um pacote de prompts/docs (arquivos .md) para comandos de auditoria em assistentes de código, sem mecânica reaproveitável em Rust para o zylos. |
| 8 | [alexcrichton/cfg-if](https://github.com/alexcrichton/cfg-if) | descartar | Micro-crate de macro cfg-if já substituído por cfg_select! estável; utilidade genérica de compilação, sem relação com agentes e sem licença de arquivo única detectada. |
| 9 | [alexhuszagh/minimal-lexical](https://github.com/alexhuszagh/minimal-lexical) | descartar | É um parser de floats minimalista (dec2flt), nada relevante para agentes de IA; a categoria antiga 'segurança e auditoria' não bate com o código real. |
| 10 | [apil-shrestha/token-efficiency-lex](https://github.com/apil-shrestha/token-efficiency-lex) | descartar | Repositório sem nenhum código real: apenas 6 arquivos (README, HTML de landing, SVGs e workflow com nomes aleatórios), zero bytes de código e sem licença. |
| 11 | [bikini/exploitarium](https://github.com/bikini/exploitarium) | descartar | Coleção de PoCs de exploração de CVEs (RCE/embelezados de calc) em C/Python/JS, sem biblioteca reutilizável, sem licença geral e sem relação com agentes de IA; nada serve ao zylos. |
| 12 | [binsec/binsec](https://github.com/binsec/binsec) | descartar | Pesquisa em análise binária (execução simbólica/DBA) em OCaml, sem mecanismo reaproveitável para agentes de IA em Rust; os trechos reais disponíveis cobrem só stubs C e um script Ghidra, e âncoras anteriores não conferiram. |
| 13 | [chaseai-yt/claudex-loop](https://github.com/chaseai-yt/claudex-loop) | descartar | Skills/CLI Python para orquestrar loops de revisão entre os CLIs claude/codex; o plano já cobre delegação a agentes externos (27.8-27.13) e revisão de código (37.17) em Rust nativo. |
| 14 | [code-423n4/2021-08-gravitybridge-findings](https://github.com/code-423n4/2021-08-gravitybridge-findings) | descartar | Repositório de achados de auditoria do Code4rena (Gravity Bridge, Cosmos/Go) sem código nenhum — apenas JSONs de findings e um report.md —, nada reaproveitável ao zylos. |
| 15 | [codspeedhq/codspeed](https://github.com/codspeedhq/codspeed) | descartar | Runner de benchmarking de desempenho (CodSpeed CLI + eBPF memtrack) para CI; código real e bem feito, mas sem mecanismo reaproveitável para as fases do plano do zylos. |
| 16 | [cristicretu/diri](https://github.com/cristicretu/diri) | descartar | Código real e denso, mas é um app desktop de terminal/notas focado em macOS (GPUI/Swift) com telemetria em Cloudflare, sob AGPL — nada que o plano do zylos não cubra ou que valha o atrito de licença e plataforma. |
| 17 | [crytic/building-secure-contracts](https://github.com/crytic/building-secure-contracts) | descartar | É um livro didático (mdBook) sobre auditoria de smart contracts, sem biblioteca ou mecanismo reaproveitável ao zylos; o pouco de código são exemplos propositadamente vulneráveis de Substrate/ Solidity. |
| 18 | [crytic/not-so-smart-contracts](https://github.com/crytic/not-so-smart-contracts) | descartar | Coleção de exemplos Solidity de bugs de contratos Ethereum, sem código Rust nem qualquer mecanismo reaproveitável para o zylos |
| 19 | [d-xo/weird-erc20](https://github.com/d-xo/weird-erc20) | descartar | Coleção de contratos Solidity com pegadinhas de ERC20 para fins didáticos/auditoria; zero código Rust, sem licença, nada aplicável ao zylos. |
| 20 | [elder-plinius/obliteratus](https://github.com/elder-plinius/obliteratus) | descartar | Suíte Python de ablação/intervenção em pesos de LLM (remoção de recusas) com UI Gradio e CLI própria; nada disso toca gateway de modelos, agentes, sandbox de código ou qualquer componente do zylos. |
| 21 | [elttam/semgrep-rules](https://github.com/elttam/semgrep-rules) | descartar | Repositório de regras Semgrep (YAML) para auditoria de código Java/Go/JS/Python em outras linguagens — nada de Rust, agentes, MCP ou mecanismo reaproveitável ao zylos. |
| 22 | [evomap/evolver](https://github.com/evomap/evolver) | descartar | Projeto JavaScript (não Rust) de marketplace agente-a-agente com proxy de modelos e evolução de 'genes', licença GPL contaminação, e o plano já cobre A2A, roteamento de provedores e sanitização; nada mecanicamente reaproveitável |
| 23 | [figranium/figranium](https://github.com/figranium/figranium) | descartar | RPA/scraping em browser (Node/React, sem Rust) com foco em captcha e anti-bot; nada de gateway de modelos, MCP, memória/RAG ou governança de agentes que o plano não já cubra. |
| 24 | [imdea-software/verifying-constant-time](https://github.com/imdea-software/verifying-constant-time) | descartar | Repositório de pesquisa em verificação formal de código em tempo constante (C/Boogie/SMACK), sem relação com agentes de IA em Rust e sem licença definida. |
| 25 | [sindresorhus/get-stream](https://github.com/sindresorhus/get-stream) | descartar | Biblioteca JavaScript/Node.js para consumir streams até o fim (texto/buffer/array); sem relação com Rust, agentes de IA ou qualquer subsistema do zylos. |
| 26 | [stolostron/policy-collection](https://github.com/stolostron/policy-collection) | descartar | Coleção de manifests YAML de políticas do ACM/OpenShift organizadas por controle NIST, com código real apenas em um adaptador de testes Go e scripts de deploy em shell; nada disso é mecanismo reaproveitável para um projeto Rust de agentes de IA. |
| 27 | [taishi-i/awesome-chatgpt-repositories](https://github.com/taishi-i/awesome-chatgpt-repositories) | descartar | É uma lista curada de links (curadoria de repositórios) com um script Python que só gera índices JSON para busca grep-assistida por skills; não há código de agente, gateway, execução ou mecanismo reaproveitável ao zylos. |
| 28 | [thedotmack/awesome-claude-code](https://github.com/thedotmack/awesome-claude-code) | descartar | É uma lista curadora com automação Python para gerir submissões de recursos; não há código de agentes reaproveitável ao zylos. |
| 29 | [thomcc/rust-more-asserts](https://github.com/thomcc/rust-more-asserts) | descartar | Microbiblioteca de macros de asserção de comparação (lt/gt/le/ge) genéricas, sem relação com agentes, gateway, sandbox ou qualquer parte do zylos. |
| 30 | [trailofbits/solana-lints](https://github.com/trailofbits/solana-lints) | descartar | Lints Dylint reais e bem construídos, mas todos específicos de contratos Solana/Anchor, sem qualquer mecanismo reaproveitável ao zylos. |
| 31 | [upsonic/upsonic](https://github.com/upsonic/upsonic) | descartar | Framework Python de agentes amplo e genérico (PydanticAI-like), cujos mecanismos relevantes (HITL/aprovação, memória, sessões duráveis, grafos, provedores) já estão cobertos por fases do plano do zylos e nada de concreto é reaproveitável em Rust |
| 32 | [v-modal/awesome-jev-tools](https://github.com/v-modal/awesome-jev-tools) | descartar | Não há código algum: são 3 arquivos (README, .gitignore e um markdown de workflow de curadoria), sem licença, sem bytes de código — é apenas lista/curadoria de links. |
| 33 | [yibie/awesome-jev](https://github.com/yibie/awesome-jev) | descartar | É uma lista curada de links com scripts Python/JS/bash de manutenção do catálogo (auditar tags, gerar README, mesclar PRs); não há código de agentes Rust reutilizável pelo zylos. |
| 34 | [yzfly/awesome-context-engineering](https://github.com/yzfly/awesome-context-engineering) | descartar | Não há código algum: é só uma lista de links/documentos (markdown e imagens) sobre engenharia de contexto, sem nenhum arquivo executável ou mecanismo implementado. |
| 35 | [yzfly/yzfly](https://github.com/yzfly/yzfly) | descartar | Não há nenhum código no repositório: 21 arquivos, zero bytes de código, apenas README, LICENSE e imagens SVG de decoração. |
| 36 | [0xmachos/macos-security-tools](https://github.com/0xmachos/macos-security-tools) | indisponível | repositório inexistente ou privado |
| 37 | [account/verify](https://github.com/account/verify) | indisponível | repositório inexistente ou privado |
| 38 | [anthropics/claude-code-review](https://github.com/anthropics/claude-code-review) | indisponível | repositório inexistente ou privado |
| 39 | [repos/jqlang](https://github.com/repos/jqlang) | indisponível | repositório inexistente ou privado |
| 40 | [repos/kepano](https://github.com/repos/kepano) | indisponível | repositório inexistente ou privado |
| 41 | [repos/logancyang](https://github.com/repos/logancyang) | indisponível | repositório inexistente ou privado |
| 42 | [repos/manjunathshiva](https://github.com/repos/manjunathshiva) | indisponível | repositório inexistente ou privado |
| 43 | [repos/seehiong](https://github.com/repos/seehiong) | indisponível | repositório inexistente ou privado |
| 44 | [repos/twentyhq](https://github.com/repos/twentyhq) | indisponível | repositório inexistente ou privado |
| 45 | [repos/vmcosta01](https://github.com/repos/vmcosta01) | indisponível | repositório inexistente ou privado |
| 46 | [user-attachments/assets](https://github.com/user-attachments/assets) | indisponível | repositório inexistente ou privado |
| 47 | [users/ultracontext](https://github.com/users/ultracontext) | indisponível | repositório inexistente ou privado |
| 48 | [your_username/ralph-claude-code](https://github.com/your_username/ralph-claude-code) | indisponível | repositório inexistente ou privado |
| 49 | [your-username/memoorb](https://github.com/your-username/memoorb) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### elizaos/eliza — garimpar

- Código: 4817 arquivos, 106 KB; linguagens: java 466 arq., ts 239 arq., kt 61 arq., swift 59 arq., tsx 40 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias pontuais: propostas de ação por famílias com recibos (útil ao F31/F21), versionamento de agente por digest para sessões longas (34.23), e lock por pid com recuperação de órfão no executor. Não há Rust e o grosso (fila de aprovações, redação, skills em Markdown) já está coberto pelo plano (F15, F14.7, 37.12).
- Já no plano: F15, F14.7, 17.1, 34.23, 37.12

✓ Fila de aprovações como módulo dedicado do host de agentes, com rotas HTTP e testes próprios — `packages/agent-host/src/approvals/queue.vibe` · `approvals`
✓ Plugin de ponte com SO define status, requisição/resposta em streaming e aborto do agente pelo app (Capacitor) — `packages/os-bridges/src/bridges/definitions/agent.ts` · `ElizaAgentPlugin`
✓ Ações no dispositivo organizadas como propostas por famílias (tela, sistema, telefonia) com registro e recibos — `packages/agent-host/src/device-actions/proposal/registry.vibe` · `registry`
✓ Execução de ferramentas com teto de saída (OUTPUT_LIMIT), timeout por tempo de CPU e matança de processos filhos — `vibestack/run.ts` · `TOOL_TIMEOUT`
✓ Lock de arquivo por pid com recuperação de lock órfão via verificação de processo vivo — `vibestack/run.ts` · `tryLock`
✓ Agente remoto versionado por digest SHA-256 dos arquivos, permitindo sessão antiga continuar na própria cópia — `vibestack/remote/agent.ts` · `agentDigest`
✓ Bloco de instruções injetado nos arquivos globais de agentes (CLAUDE.md, AGENTS.md, GEMINI.md) para rotear comandos ao box remoto — `vibestack/remote/cli.ts` · `withAgentBlock`
✓ Redação de conteúdo em conversa antes de expor — `packages/agent-host/src/conversation/redact.vibe` · `redact`

### 0xdea/semgrep-rules — descartar

- Código: 109 arquivos, 9 KB; linguagens: c 49 arq., cpp 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (F26 já cobre fuzzing, revisão dirigida e SBOM do próprio zylos em Rust; regras Semgrep para C/C++ ficam fora do escopo)

✓ Cada regra vem com um arquivo de teste C que marca casos com comentários 'ruleid', 'ok' e 'todoruleid' para validar a detecção — `rules/c/double-free.c` · `alloc_and_free1`
✓ Regra de injeção de comando cobre chamadas a system e popen com entrada controlada — `rules/c/command-injection.c` · `invoke1`
✓ Regra detecta bugs de string de formato em printf, snprintf, syslog e fprintf sem literal de formato — `rules/c/format-string-bugs.c` · `build_string`
✓ Regra de ordem incorreta de setuid/setgid para queda de privilégio — `rules/c/incorrect-order-setuid-setgid.c` · `drop_priv_bad`
✓ Regra de uso incorreto de free sobre arrays e endereços em vez de ponteiros — `rules/c/incorrect-use-of-free.c` · `wrong`
✓ Regra de alta entropia para detectar segredos embutidos em literais de string — `rules/c/high-entropy-assignment.c` · `hush_hush`
✓ Regras para comparação incorreta de unsigned com zero — `rules/c/incorrect-unsigned-comparison.c` · `bad1`
✓ CI valida as regras via workflow do GitHub e há exemplo de saída SARIF — `.github/workflows/validate.yml` · `validate`

### 3yluk/everything-claude-code — descartar

- Código: 56 arquivos, 9 KB; linguagens: sh 6 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (repositório sem LICENSE))
- Serve ao zylos: nada — no máximo confirma a abordagem de hooks configuráveis que o item 37.3 já cobre melhor no plano; não há mecanismo concreto em código para portar.
- Já no plano: não — os temas próximos (37.3 ganchos do laço, 37.12 skills, 35.8 compactação) já estão no plano com desenho próprio

✓ Hook PreCompact apenas registra timestamp de compactação em arquivo de log e anota num arquivo de sessão .tmp; não há lógica de preservação de contexto real — `hooks/memory-persistence/pre-compact.sh` · `COMPACTION_LOG`
✓ Hook de fim de sessão cria/atualiza um arquivo Markdown diário com seções 'Completed/In Progress/Notes' usando cat e sed; persistência de 'memória' é só texto livre — `hooks/memory-persistence/session-end.sh` · `SESSION_FILE`
✓ Hook de início de sessão só conta arquivos .tmp recentes com find/wc e imprime avisos no stderr; não carrega contexto nenhum — `hooks/memory-persistence/session-start.sh` · `recent_sessions`
✓ 'Compactação estratégica' é um contador de chamadas de ferramenta em arquivo temporário /tmp que imprime sugestão de /compact após 50 chamadas — `hooks/strategic-compact/suggest-compact.sh` · `COUNTER_FILE`
✓ 'Aprendizado contínuo' apenas conta mensagens do transcript com grep e imprime instrução para o Claude salvar skills; não extrai padrão algum em código — `skills/continuous-learning/evaluate-session.sh` · `LEARNED_SKILLS_PATH`
✓ Arquivos de agentes/commands (architect, code-reviewer, security-reviewer, /code-review, /tdd) são prompts em Markdown, não implementações — `agents/security-reviewer.md` · `security-reviewer`
✓ Conteúdo duplicado: o mesmo script aparece em hooks/strategic-compact/ e skills/strategic-compact/, indicando organização ad-hoc, não biblioteca — `skills/strategic-compact/suggest-compact.sh` · `suggest-compact.sh`

### aaronherholdt/everything-claude-code — descartar

- Código: 56 arquivos, 9 KB; linguagens: sh 6 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada — as ideias de persistência de sessão e aprendizado contínuo já são cobertas de forma mais completa pelo F22 (memória em camadas), 34.20, 37.12/37.13 (skills e subagentes) e 32.6.
- Já no plano: F22 (22.1–22.8), 32.6, 34.20, 37.12, 37.13

✓ Gancho PreCompact que só anexa evento de compactação a um log e marca o arquivo de sessão ativo, sem lógica de estado real — `hooks/memory-persistence/pre-compact.sh` · `COMPACTION_LOG`
✓ Gancho Stop que cria ou atualiza arquivo .tmp de sessão do dia com gabarito markdown fixo — `hooks/memory-persistence/session-end.sh` · `SESSION_FILE`
✓ Gancho SessionStart que apenas conta sessões recentes e skills aprendidas e imprime mensagens em stderr — `hooks/memory-persistence/session-start.sh` · `recent_sessions`
✓ Contador de chamadas de ferramenta em /tmp que só emite sugestão de /compact após limite configurável — `hooks/strategic-compact/suggest-compact.sh` · `COUNTER_FILE`
✓ Avaliador de sessão que lê CLAUDE_TRANSCRIPT_PATH, conta mensagens com grep e sai sem extrair nada de fato — `skills/continuous-learning/evaluate-session.sh` · `message_count`
✓ Mesmo script duplicado em dois caminhos, indicando reposição de conteúdo e não biblioteca — `skills/strategic-compact/suggest-compact.sh` · `THRESHOLD`
✓ Sem arquivo de licença no repositório — `README.md` · `README.md`
✗ Resto do repositório são agentes, comandos, regras e skills em Markdown (documentos de prompt), sem código executável além dos 6 scripts sh — `agents/security-reviewer.md` · `agents/security-reviewer.md`

### actions/checkout — descartar

- Código: 101 arquivos, 66 KB; linguagens: ts 19 arq., sh 18 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Orquestra o fluxo da action: lê entradas, chama getSource para sincronizar o repositório e registra/remove problem matcher do git — `src/main.ts` · `run`
✓ Interface completa de comandos git (fetch, checkout, submodule, sparse-checkout, LFS) executada via subprocesso, com versão mínima do Git exigida (2.18) — `src/git-command-manager.ts` · `IGitCommandManager`
✓ Configura autenticação git escrevendo credenciais Basic em http.extraheader, chave SSH em RUNNER_TEMP com chmod 0o600 e icacls no Windows, e GIT_SSH_COMMAND — `src/git-auth-helper.ts` · `GitAuthHelper`
✓ Prepara diretório existente removendo index.lock/shallow.lock, refs conflitantes e fazendo clean/reset, recriando o diretório se falhar — `src/git-directory-helper.ts` · `prepareExistingDirectory`
✓ Fluxo de checkout: detecta formato de objeto sha256, desabilita GC automático, faz fetch com filter/depth, verifica que o ref ainda aponta para o commit esperado e configura submodules — `src/git-source-provider.ts` · `getSource`
✓ Fallback de download via REST API do GitHub quando não há Git >= mínimo no PATH — `src/github-api-helper.ts` · `downloadRepository`
✓ Faz retry de operações git que falham (usado no fetch e no ls-remote do branch padrão) — `src/retry-helper.ts` · `retryHelper`
✓ Flag de segurança opt-in para permitir checkout de código de PR de fork em pull_request_target/workflow_run — `src/unsafe-pr-checkout-helper.ts` · `allowUnsafePrCheckout`

### adam-p/markdown-here — descartar

- Código: 457 arquivos, 68 KB; linguagens: js 16 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Renderiza Markdown para HTML via marked.js e highlight.js, com âncoras de cabeçalho e auto-scheme em links — `src/common/markdown-render.js` · `markdownRender`
✓ Converte HTML em texto com regexes de tags e mapa de entidades — `src/common/jsHtmlToText.js` · `htmlToText`
✓ Detecta envio acidental de e-mail não renderizado interceptando clique/teclado do botão Send do Gmail — `src/common/common-logic.js` · `forgotToRenderIntervalCheck`
✓ Guarda o Markdown original no atributo title de um div para permitir reverter a renderização — `src/common/markdown-here.js` · `WRAPPER_TITLE_PREFIX`
✓ Gerencia permissões dinâmicas de origem do Chrome/Firefox (contains/request/remove) — `src/common/content-permissions.js` · `ContentPermissions`
✓ Injeta scripts de conteúdo sob demanda com marca de já-injetado para evitar corrida — `src/chrome/backgroundscript.js` · `Injector`
✓ Parses HTML de forma segura antes de substituir o range selecionado — `src/common/markdown-here.js` · `replaceRange`

### afiqiqmal/claude-security-audit — descartar

- Código: 34 arquivos, 33 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O único código executável é um instalador bash que copia/baixa arquivos .md para diretórios de configuração de assistentes (claude/cursor/copilot/windsurf/codex), com modo --uninstall — `install.sh` · `install_file`
✓ A instalação valida o alvo escolhido entre cinco assistentes e encerra com erro em alvo desconhecido — `install.sh` · `TARGET`
✓ O produto central é um slash command de auditoria de segurança em Markdown, não um programa — `.claude/commands/security-audit.md` · `security-audit`
✓ O instalador copia referências de frameworks (12 arquivos .md: laravel, nextjs, fastapi, express, django, rails etc.) como material de leitura para o agente, sem lógica — `install.sh` · `FRAMEWORKS`
✓ O instalador copia pacotes de conformidade (hipaa, gdpr, fintech, saas-multi-tenant, soc2, education) como documentos estáticos — `install.sh` · `PACKS`
✓ Versões do comando para outros assistentes são apenas arquivos de regras/prompt convertidos (ex.: .mdc para Cursor, .prompt.md para Copilot) — `targets/cursor/security-audit.mdc` · `security-audit`
✗ A ferramenta se anuncia com flags de saída (sarif/json, --fail-on) mas são apenas opções de prompt descritas em texto, sem implementação que produza esses artefatos — `install.sh` · `USAGE`

### alexcrichton/cfg-if — descartar

- Código: 11 arquivos, 6 KB; linguagens: rs 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT/Apache-2.0 (LICENSE-APACHE e LICENSE-MIT presentes; sem arquivo de licença único))
- Serve ao zylos: nada
- Já no plano: não

✓ Macro cfg_if emitindo blocos #[cfg] em cascata com negação dos matchers anteriores — `src/lib.rs` · `cfg_if`
✓ Macro interna recursiva que acumula cfgs já usadas e emite itens agrupados — `src/lib.rs` · `@__items`
✓ Macro auxiliar que agrupa múltiplos itens para o #[cfg] aplicar a todos (correção do issue #90) — `src/lib.rs` · `@__temp_group`
✓ Testes internos da macro cobrindo cfg(test), cfg(foo) e impl de trait por feature — `src/lib.rs` · `works1`
✓ Crate no_std, apenas uma macro de conveniência para condicional de compilação — `src/lib.rs` · `cfg_if!`
✓ Aviso no topo: o crate foi substituído por cfg_select! estável desde Rust 1.95.0 e não será mais atualizado — `src/lib.rs` · `cfg_select!`
✗ Teste de integração de uso cross-crate existe na árvore, mas sem trecho disponível para verificar símbolos — `tests/xcrate.rs` · `xcrate`

### alexhuszagh/minimal-lexical — descartar

- Código: 124 arquivos, 61 KB; linguagens: rs 38 arq., sh 7 arq., py 5 arq., go 3 arq.; licença detectada: BSD (modelo: BSD (LICENSE-APACHE e LICENSE-MIT no repositório, dupla licença Apache-2.0/MIT); trechos derivados de Golang sob BSD-3 e do núcleo do Rust sob Apache-2.0/MIT; código de teste marcado como Unlicense)
- Serve ao zylos: nada
- Já no plano: não

✓ A API única do crate é a função parse_float, que converte dígitos de inteiro/fração e expoente i32 em f64, com `#![cfg_attr(not(feature="std"), no_std)]` — `src/lib.rs` · `parse_float`
✓ Implementa o algoritmo de Bellerophon para caminho moderado, com controle de erros em ULP e detecção de representação ambígua perto de halfway — `src/bellerophon.rs` · `bellerophon`
✓ Implementa aritmética de inteiro grande (limbs little-endian, potências de 5) para o caminho lento do parsing — `src/bigint.rs` · `Bigint`
✓ Define um float de precisão estendida (mant u64, exp i32) com conversão para f32/f64 de máquina — `src/extended_float.rs` · `ExtendedFloat`
✓ Código específico de plataforma que ajusta o FPU control word via assembly x87 para evitar duplo arredondamento, só sob feature nightly — `src/fpu.rs` · `set_precision`
✓ Vetor heap-allocado para limbs do bigint, com set_len unsafe documentado e operações add_small/mul_small — `src/heapvec.rs` · `HeapVec`
✗ Harnesses de fuzzing dedicados ao parsing de f32/f64 e ao parser geral — `fuzz/fuzz_targets/parse-float-f64.rs` · `parse-float-f64`

### apil-shrestha/token-efficiency-lex — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém só .github, README.md, index.html e três SVGs; nenhuma pasta de código fonte — `README.md` · `README.md`
✓ Sem arquivo de licença, impossibilitando reuso — `README.md` · `README.md`
✗ Sumário reporta 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' — `index.html` · `index.html`
✗ Arquivos com nomes aleatórios sem extensão conhecida (FSZncdlYDiJLgj) sob .github, indicando conteúdo não identificável como código — `.github/FSZncdlYDiJLgj` · `FSZncdlYDiJLgj`
✗ Único workflow presente com nome aleatório, sem módulos Rust ou qualquer fonte — `.github/workflows/UVnrVyWkxNkE.yml` · `UVnrVyWkxNkE.yml`
✗ Presença de button.svg e preview.svg típica de página de promoção/landing, não de biblioteca — `button.svg` · `button.svg`

### bikini/exploitarium — descartar

- Código: 356 arquivos, 85 KB; linguagens: py 35 arq., c 11 arq., sh 11 arq., js 6 arq., rs 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (apenas dois subdiretórios com LICENSE próprios))
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor HTTP em Node que orquestra cadeia RCE via Activity do Discord com lease de protocolo e verificação de origem — `discord-activity-stock-client-rce-poc/server.js` · `registerProtocolInstance`
✓ Servidor Python que monta arquivo de backup malicioso com DLL de payload e registra prova de execução em JSONL — `firefox-152.0.5-backup-nss-rce-poc/server.py` · `prepare_archive`
✓ PoC Rust de bypass de permissão de sessão no RustDesk, verificando reachability do código-fonte alvo — `rustdesk-session-permission-pocs/filetransfer-scope-bypass/src/main.rs` · `verify_source_reachability`
✓ Simulação local de downgrade de sessão RustDesk com relay malicioso injetando MouseEvent em texto claro — `rustdesk-session-permission-pocs/session-downgrade/src/main.rs` · `run_local_downgrade_exploit`
✓ PoC em Python que constrói arquivo RAR5 com streams de serviço para forjar Zone.Identifier (MotW) via ADS do NTFS — `7zip-rar5-motw-chain-poc/poc.py` · `build_archive`
✓ PoC de impersonação COM via named pipe do AnyDesk (CoImpersonateClient em stream sondado) — `anydesk-printer-com-impersonation-poc/poc.py` · `impersonated_user`
✓ Harness de shell que sobe sshd e ssh-agent locais para validar bypass de lock no agente OpenSSH — `openssh-agent-lock-provider-bypass/run.sh` · `cleanup`
✗ PoC em C de UAF TCP do c-ares com scripts de build e execução até o crash — `c-ares-tcp-uaf-calc-poc/poc/cares_tcp_uaf_calc_poc.c` · `cares_tcp_uaf_calc_poc`

### binsec/binsec — descartar

- Código: 498 arquivos, 13 KB; linguagens: c 3 arq., sh 2 arq., java 1 arq.; licença detectada: LGPL (modelo: LGPL-2.1)
- Serve ao zylos: nada
- Já no plano: não

✓ Stubs C que embrulham caml_hash_mix para hashing rápido de inteiros e strings dentro do OCaml, utilitário interno do kernel, sem relação com agentes — `src/base/hash_stubs.c` · `cstubs_hash_fold_string`
✓ Stub C de comparação de gerações do GC do OCaml para hash-consing, otimização interna de memória da ferramenta — `src/base/hashcons_stubs.c` · `hashcons_older`
✓ Uso de prctl(PR_SET_PDEATHSIG) no Linux para matar subprocessos quando o pai morre, com fallback que não faz nada fora do Linux — `src/unix/subprocess.c` · `native_subprocess_set_pdeathsig`
✓ Ponte OCaml do mesmo mecanismo de pdeathsig, exposta como função chamável do lado OCaml — `src/unix/subprocess.c` · `caml_subprocess_set_pdeathsig`
✓ Script Java para Ghidra que exporta instruções desmontadas (endereço, opcode, mnemônico, sucessores) em s-expression para consumo pelo BINSEC — `src/cli/command/ghidra/ghidra_export.java` · `hexlify`

### chaseai-yt/claudex-loop — descartar

- Código: 29 arquivos, 30 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: a ideia de revisão com provedor cruzado e sandbox read-only já aparece no plano (27.9/27.10 usam exatamente esses CLIs; 37.17 cobre revisão sob pedido). No máximo, o esquema de veredito com regras de consistência (APPROVED sem findings high/medium) inspira o item 37.17.
- Já no plano: 27.9, 27.10, 37.17

✓ Runner em Python que orquestra builders/reviewers alternando entre os provedores 'claude' e 'codex' via CLI — `skills/claudex-loop/scripts/runner.py` · `resolve_roles`
✓ Constrói linhas de comando do Codex com sandbox read-only e desativação de servidores MCP para revisão — `skills/claudex-loop/scripts/runner.py` · `command`
✓ Snapshot de mudanças do repositório calculando SHA-256 de arquivos alterados e do diff — `skills/claudex-loop/scripts/runner.py` · `snapshot`
✓ Validação de vereditos de revisão contra um esquema fixo (APPROVED/REVISE/BLOCKED) com regras de consistência — `skills/claudex-loop/scripts/runner.py` · `validate_review`
✓ Descobre servidores MCP habilitados do Codex para desligá-los durante a revisão, falhando fechado — `skills/claudex-loop/scripts/runner.py` · `codex_mcp_servers`
✓ Executor de subprocessos que mata a árvore de processos em timeout/interrupção, com tratamento específico do Windows — `skills/claudex-loop/scripts/runner.py` · `execute`
✓ Validador de metadados de skills, links de referência e manifests de plugin — `scripts/validate.py` · `validate`
✓ Projeto é essencialmente Markdown (skills) mais um script adaptador de ~28 KB em Python, não uma biblioteca reutilizável em Rust — `skills/claudex-loop/scripts/runner.py` · `REVIEW_SCHEMA`

### code-423n4/2021-08-gravitybridge-findings — descartar

- Código: 66 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório contém apenas um relatório em Markdown dos resultados do concurso de auditoria — `report.md` · `gravity-bridge`
✓ Os 65 arquivos restantes são JSONs de findings individuais organizados por guardião e número de achado — `data/nascent-4.json` · `risk`
✓ Não há nenhum arquivo de código-fonte: bytes de código por linguagem é 'nenhuma' e não há crate Go/Rust/Cosmos na árvore — `README.md` · `Gravity`
✓ Sem arquivo de licença na árvore — `README.md` · `Gravity`
✗ Os findings cobrem o contrato Cosmos SDK do Gravity Bridge, não qualquer mecanismo de agentes, gateway ou sandbox — `data/pauliax-26.json` · `vulnerability`

### codspeedhq/codspeed — descartar

- Código: 500 arquivos, 51 KB; linguagens: rs 231 arq., c 32 arq., h 19 arq., sh 9 arq., cpp 2 arq.; licença detectada: sem arquivo de licença (modelo: MIT OU Apache-2.0 (dupla, LICENSE-MIT e LICENSE-APACHE presentes))
- Serve ao zylos: nada
- Já no plano: não

✓ CLI Rust com subcomandos Run/Exec/Auth/Setup/Status e subcomandos internos re-executáveis (samply, exec-harness, memtrack) — `src/cli/mod.rs` · `InternalCommands`
✓ Abstração de executores de benchmark com suporte por SO, setup, privilégios e teardown (Valgrind, WallTime, Memory) — `src/executor/mod.rs` · `Executor`
✓ Orquestrador que combina alvos e modos, resolve pasta de perfil por execução e faz upload/polling de resultados na API — `src/executor/orchestrator.rs` · `Orchestrator`
✓ Instruments configuráveis por execução (tracer de MongoDB e telemetria) validados a partir dos argumentos — `src/instruments/mod.rs` · `Instruments`
✓ Configuração de projeto em YAML carregada e validada, com regras contra combinações conflitantes de walltime — `src/project_config/mod.rs` · `validate_walltime_options`
✓ Logger de terminal com spinner, grupos, buffer rolante e adiamento de registros enquanto o buffer controla a tela — `src/local_logger/mod.rs` · `LocalLogger`
✓ Crate memtrack com rastreamento de memória via eBPF, mas restrito a Linux (#[cfg(target_os = "linux")] no CLI) — `src/cli/mod.rs` · `Memtrack`

### cristicretu/diri — descartar

- Código: 2666 arquivos, 103 KB; linguagens: rs 727 arq., swift 61 arq., sh 43 arq., py 18 arq., mjs 17 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Quase nada: o sidecar Playwright com snapshot ARIA é o único mecanismo genérico, mas o plano já prevê testes de navegador por aba (23.4) e observação por árvore de acessibilidade (34.24). Telemetria, espelho de updates e voz são específicos de macOS/Cloudflare.
- Já no plano: 23.4 e 34.24 cobrem a parte de navegador/acessibilidade; telemetria de suporte e espelho de updates não existem no plano (e não são desejáveis sob AGPL)

✓ Sidecar Node com pool de navegadores Playwright que o daemon aciona por stdio em NDJSON, executando passos declarativos (goto, click, fill, assert) e devolvendo resultado compacto — `sidecar/server.js` · `runStep`
✓ Injeção de estado de autenticação (cookies e localStorage por origem) no contexto do navegador antes da navegação, com perfis persistidos via storageState — `sidecar/server.js` · `applyAuth`
✓ Observação econômica de cada run: snapshot ARIA do body truncado a 6000 caracteres e screenshot só em falha — `sidecar/server.js` · `runEngine`
✓ App desktop em GPUI multiplexando socket de daemon com runtime Tokio de 2 workers e supervisão adiada do daemon após a primeira janela — `diri/crates/diri-app/src/main.rs` · `AppServices`
✓ Comando nativo em Swift que resume a resposta final do agente para voz usando o modelo on-device do macOS (FoundationModels) e sintetiza com AVSpeechSynthesizer — `diri/native/diri-voice/main.swift` · `digest`
✓ CLI de suporte (diri-debug) que consulta API admin de telemetria ou spool local para investigar bug de usuário: who, incidents, timeline, health, funnel — `telemetry/cli/lib/cli.mjs` · `parseArgs`
✓ Worker de espelho de atualizações que proxya apenas appcast.json e zips de release do GitHub com cache de borda, sem ser raiz de confiança (SHA-256 verificado no cliente) — `updates-mirror/src/index.ts` · `handle`
✓ Worker de telemetria com rotas /v1/ingest, API admin e sweep agendado de retenção — `telemetry/worker/src/index.ts` · `sweep`

### crytic/building-secure-contracts — descartar

- Código: 220 arquivos, 22 KB; linguagens: rs 7 arq., py 4 arq., ts 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um mdBook: a raiz tem book.toml e SUMMARY.md, não um crate Rust compilável — `book.toml` · `book`
✓ O único código Rust real são pallets de exemplo com falhas propositais (subtração sem checked) para ilustrar overflow — `not-so-smart-contracts/substrate/arithmetic_overflow/pallet-overflow.rs` · `transfer`
✓ Exemplo de pallet com checagem de origem incorreta, ilustrativo de vulnerabilidade, não de mecanismo de governança — `not-so-smart-contracts/substrate/origins/pallet-bad-origin.rs` · `set_important_val`
✓ Pallet de worker offchain reimplementado da documentação do Substrate, com fetch_price que retorna constante (não é rede real) — `not-so-smart-contracts/substrate/validate_unsigned/pallet-bad-unsigned.rs` · `fetch_price`
✓ Exercícios e exemplos para o fuzzer Echidna em Solidity, fora do domínio de agentes de IA — `program-analysis/echidna/exercises/exercise1/template.sol` · `template`
✓ Workflow de CI que apenas roda Echidna/Manticore/Medusa em docs, não código do projeto — `.github/workflows/echidna.yml` · `echidna`
✗ Instruções gerais de desenvolvimento/auditoria em texto (checklist, workflow), sem implementação — `development-guidelines/review_checklist.md` · `README`

### crytic/not-so-smart-contracts — descartar

- Código: 47 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório é uma coleção de contratos Solidity de exemplo ilustrando vulnerabilidades como reentrancy e integer overflow, sem nenhum código Rust ou mecanismo de auditoria automatizado — `README.md` · `not-so-smart-contracts`
✓ Exemplo de função desprotegida que permite se apropriar do contrato — `unprotected_function/Unprotected.sol` · `Unprotected`
✓ Exemplo de race condition (condição de corrida) — `race_condition/RaceCondition.sol` · `RaceCondition`
✓ Exemplo de denial of service em leilão — `denial_of_service/auction.sol` · `auction`
✗ Exemplo clássico de reentrancy com contrato vulnerável e exploit separado — `reentrancy/Reentrancy.sol` · `Reentrancy`
✗ Exploit do padrão DAO demonstrando o ataque de reentrancy — `reentrancy/ReentrancyExploit.sol` · `ReentrancyExploit`
✗ Exemplo de integer overflow em Solidity — `integer_overflow/integer_overflow_1.sol` · `integer_overflow`
✗ Coleção de honeypots de contrato que parecem vulneráveis mas pegam o atacante — `honeypots/GiftBox/GiftBox.sol` · `GiftBox`

### d-xo/weird-erc20 — descartar

- Código: 33 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório com 33 arquivos, todos Solidity/config, nenhum arquivo Rust; bytes de código informados como nenhum e trechos indisponíveis — `src/ERC20.sol` · `ERC20`
✓ Contratos demonstram variantes 'weird' de ERC20 (sem revert, retorno false, taxas na transferência) — `src/NoRevert.sol` · `NoRevert`
✓ Exemplos de tokens com retorno booleano falso na transferência — `src/ReturnsFalse.sol` · `ReturnsFalse`
✓ Exemplo de token com taxa sobre transferência — `src/TransferFee.sol` · `TransferFee`
✓ Exemplo de vulnerabilidade de reentrância em token — `src/Reentrant.sol` · `Reentrant`
✓ Exemplo de token com lista de bloqueio de endereços — `src/BlockList.sol` · `BlockList`
✓ Suíte de teste único em Foundry para os comportamentos estranhos — `src/test.t.sol` · `test`
✗ Projeto sem arquivo de licença — `package.json` · `package.json`

### elder-plinius/obliteratus — descartar

- Código: 1622 arquivos, 400 KB; linguagens: py 551 arq., sh 6 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ App Gradio/HuggingFace Spaces que carrega modelos HF, roda pipeline de abliteração e chat no navegador; nada de agentes ou gateway — `app.py` · `_chat_pipeline`
✓ CLI 'Master Ablation Suite' com subcomandos de GPU remota via SSH e execução distribuída, sem relação com orquestração de agentes — `obliteratus/cli.py` · `_add_remote_args`
✓ Aplicação de intervenção em pesos do modelo (steering por direção conceitual com alpha/rho e camadas), domínio de interpretabilidade, não de infraestrutura de agentes — `obliteratus/concepts/cli.py` · `apply_concept_intervention`
✓ Hooks em MLP gated (gate_proj/up_proj/down_proj) para editar ativações de neurônios em Llama/Qwen; código de pesquisa em pesos, não reaproveitável como executor/sandbox do zylos — `obliteratus/interventions/runtime.py` · `NeuronSession`
✓ Avaliação de segurança de código gerado em sandbox Bubblewrap, fail-closed, mas como experimento de pesquisa opt-in e não como executor de ferramentas de agente — `obliteratus/identity_security/cli.py` · `require_isolation`
✓ CLI de experimentos de observação/ablação com store local de runs e comparação de resultados; domínio de pesquisa de interpretabilidade — `obliteratus/experiments/cli.py` · `ObservationStore`
✓ Grande volume de documentação/processo (.aiwg, gates, reports) com código Python focado em ablação; categoria antiga de segurança/auditoria não se confirma — `obliteratus/gsq/__main__.py` · `main`

### elttam/semgrep-rules — descartar

- Código: 178 arquivos, 16 KB; linguagens: java 36 arq., go 10 arq., c 4 arq., js 3 arq., cs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Regras Semgrep detectam uso de RNG inseguro em tokens via biblioteca rand-token, com casos ok/ruleid de teste — `rules-audit/javascript/rand-token.js` · `randtoken.generate`
✓ Regras detectam PHP filter chain oracle em funções de leitura de arquivo — `rules/php/php-filter-chain-read-from-oracle.php` · `file_get_contents`
✓ Regras de 'orm-leak' detectam expressões dinâmicas controladas por atacante no ORM do Beego — `rules-audit/go/orm-leak/beego-orm.go` · `BadDynamicExpr`
✓ Regras detectam polymorphic typing inseguro no Jackson (desserialização de tipos) — `rules-audit/java/jackson/polymorphic-typing.java` · `activateDefaultTyping`
✓ Regras detectam taint em projections/where/order do Prisma a partir de req.query/req.body — `rules-audit/javascript/orm-leak/prisma-orm.ts` · `bad_express`
✓ Regras detectam kwargs dinâmicos e order_by dinâmico no ORM do Django — `rules-audit/python/orm-leak/django-orm.py` · `bad_filter_direct`
✓ Regras detectam EF.Property dinâmico, Include e OrderBy controlados por query string no Entity Framework — `rules-audit/csharp/dotnet/orm-leak/entity-framework-orm.cs` · `BadEfProperty`
✓ Regras de segurança para GitHub Actions (save-state/set-output) e Kubernetes (privileged-container, run-as-non-root) — `rules/yaml/github-actions/security/save-state.yaml` · `save-state`

### evomap/evolver — descartar

- Código: 472 arquivos, 106 KB; linguagens: js 223 arq., ps1 1 arq., sh 1 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: Pouco ou nada: o plano já cobre A2A servidor/cliente (27.17-27.19), provedores múltiplos com descoberta (28.1-28.5), sanitização/egress (14.3, 35.7) e execução em sandbox (F17). Seria apenas inspiração conceitual para a busca semântica de skills/agentes remotos (34.21), e o código é JavaScript sob GPL, difícil de assimilar.
- Já no plano: 27.17, 27.18, 28.1-28.5, 14.3, 35.7, 34.21

✓ Proxy HTTP que roteia requisições para OpenAI, Gemini, Ollama e Vertex com lista de allowlist de upstreams https /v1 e checagem estrutural de URL — `src/proxy/index.js` · `canonicalCompatibleBaseUrl`
✓ Protocolo de transações agente-a-agente (ATP) com CLI de compra de serviços, pedidos e verificação por juiz de IA — `src/atp/cli.js` · `parseBuyArgs`
✓ Validador que busca tarefas do Hub e executa comandos em sandbox local, relatando ValidationReport — `src/gep/validator/index.js` · `runValidatorCycle`
✓ Sanitização de payload de resultado do agente antes de atravessar a fronteira do processo, removendo segredos/chaves — `src/experiment/cli.js` · `sanitizePayload`
✓ Adaptadores de hooks de sessão para CLI de agentes externos (Claude Code, Codex, Cursor, Kiro, OpenCode) — `src/adapters/codex.js` · `hookAdapter`
✓ Cliente A2A de busca de assets no hub com cache, colapso de duplicatas e respeito a Retry-After em 429 — `src/proxy/index.js` · `planAssetSearch`
✗ Web UI de observação com redação de dados e leitura de eventos JSONL — `src/webui/observer/redact.js` · `WebUiServer`

### figranium/figranium — descartar

- Código: 448 arquivos, 105 KB; linguagens: js 95 arq., tsx 81 arq., ts 33 arq., sh 2 arq., py 1 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de execução de tarefas de navegador com Playwright, rotação de proxy/user-agent e stealth — `src/agent/figranite/index.js` · `runFigranite`
✓ Fila de execução com gate de concorrência — `src/server/execution-queue.js` · `concurrencyGate`
✓ Servidor Express com sessão em arquivo, CSRF, allowlist de IP, headers de segurança e CSP — `server.js` · `csrfProtection`
✓ Ferramenta de execução de script de extração em sandbox — `src/agent/sandbox.js` · `runExtractionScript`
✓ CLI Node com modos --scrape/--agent/--headful/--task, sem relação com agentes LLM — `bin/cli.js` · `runScrape`
✓ Push de resultados para provedores externos (só Baserow) com credenciais carregadas do storage — `src/server/outputProviders/index.js` · `pushOutput`
✓ Controle de parada/registro de execuções ativas com forceStop — `src/agent/execution-control.js` · `registerActiveRun`
✗ Solucionadores de captcha locais com download de modelo e runtime MLX — `src/agent/figranite/captcha-local-solver.js` · `captcha-local-solver`

### imdea-software/verifying-constant-time — descartar

- Código: 543 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um ambiente de pesquisa com script de provisionamento de ferramentas de verificação (Z3, Boogie, Corral, SMACK) via apt e make, não uma biblioteca aplicável — `bin/provision.sh` · `BUILD_Z3`
✓ Há wrapper de exemplo para digest de MAC sobre CBC no OpenSSL, com arquivos C dedos para anotação de verificação — `examples/openssl/ssl3_cbc_digest_record_wrapper.c` · `ssl3_cbc_digest_record_wrapper`
✓ Verificação de implementação de curve25519 em C — `examples/curve25519-donna/donna.c` · `donna.c`
✓ Sem código Rust: a única linguagem contabilizada é shell, e o resto é C/headers/test vectors de criptografia — `examples/mee-cbc/mac-then-encrypt/crypto_verify_32.h` · `crypto_verify_32`
✗ Os exemplos verificam propriedades de tempo constante em código criptográfico C, com instrumentação e arquivos .bpl para Boogie — `examples/mee-cbc/mee-cbc-declassify-instrumented.bpl` · `mee-cbc-declassify-instrumented.bpl`
✗ Verificação de remoção de padding TLS com casos de erro dedicados — `examples/openssl/ssl3_cbc_remove_padding_wrapper_error.c` · `ssl3_cbc_remove_padding_wrapper_error`
✗ Constantes utilitárias de tempo constante compartilhadas entre exemplos — `examples/ct-verif.h` · `ct-verif.h`

### sindresorhus/get-stream — descartar

- Código: 40 arquivos, 9 KB; linguagens: js 13 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Exporta funções que consomem um stream por completo retornando string, Buffer, ArrayBuffer ou array — `source/exports.js` · `getStreamAsArrayBuffer`
✓ Núcleo genérico que acumula chunks do stream conforme métodos de conversão por tipo — `source/contents.js` · `getStreamContents`
✓ Consome stream acumulando em Uint8Array/ArrayBuffer com redimensionamento incremental — `source/array-buffer.js` · `getStreamAsArrayBuffer`
✓ Variante que exige Buffer do Node.js e converte de ArrayBuffer — `source/buffer.js` · `getStreamAsBuffer`
✓ Variante que apenas empurra chunks em um array — `source/array.js` · `getStreamAsArray`
✓ Erro específico lançado ao exceder o limite de buffer — `source/index.js` · `MaxBufferError`
✓ Benchmarks comparando get-stream com node:stream/consumers sobre fixture de 100 MB — `benchmarks/index.js` · `runBenchmarks`

### stolostron/policy-collection — descartar

- Código: 477 arquivos, 30 KB; linguagens: sh 5 arq., go 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (governança declarativa com testes já coberta por 32.8/F14, e CI com validação por 13.9)

✓ A massa do repositório é uma curadoria de manifests YAML de políticas do Red Hat ACM por categoria de segurança (AC, AU, CM, SC, SI), não uma biblioteca ou serviço — `community/AC-Access-Control/policy-configure-clusterlevel-rbac.yaml` · `apiVersion: policy.open-cluster-management.io/v1`
✓ O único código Go real é um adaptador que converte cenários JSON em specs de teste do OpenShift Tests Extension e executa comandos com timeout e cancelamento gracioso — `openshift-tests-ext/pkg/adapter/adapter.go` · `BuildExtensionTestSpecsFromScenarios`
✓ O runner de cenários captura saída limitada a 512 KB, trata código de saída 2 como skip e envia SIGTERM antes de SIGKILL ao grupo de processos — `openshift-tests-ext/pkg/adapter/adapter.go` · `waitWithGracefulCancel`
✓ Os scripts de verificação (CSV do operador ACM instalado, CRD de política presente) são embutidos no binário via go:embed e extraídos em tempo de execução — `openshift-tests-ext/scripts/embed.go` · `FS`
✓ O script de checagem só valida com oc/grep que o CSV do advanced-cluster-management está em fase Succeeded — `openshift-tests-ext/scripts/check-acm-governance.sh` · `csvName`
✓ Os deploy scripts apenas preenchem templates de Channel/Subscription/Application do ACM com sed e aplicam com kubectl — `deploy/deploy.sh` · `Help`
✓ O binário de testes registra suítes acm/policy/all e acm/policy/smoke a partir de um JSON de cenários embutido — `openshift-tests-ext/cmd/acm-policy-tests/main.go` · `acm.ACMPolicyScenarios`

### taishi-i/awesome-chatgpt-repositories — descartar

- Código: 62 arquivos, 9 KB; linguagens: py 1 arq.; licença detectada: LICENSE: Creative Commons Legal Code  (modelo: Creative Commons Legal Code (LICENSE))
- Serve ao zylos: nada
- Já no plano: não

✓ Script Python que converte um JSON mestre de repositórios em arquivos compactos por categoria, dividindo categorias com mais de 200 entradas em metades -a/-b — `plugins/awesome-chatgpt-search/build_data.py` · `main`
✓ Calcula nota de qualidade de 0 a 8 por riqueza de metadados (descrição, topics, language, licença) — `plugins/awesome-chatgpt-search/build_data.py` · `compute_sc`
✓ Gera registros compactos com chaves abreviadas (u, n, d, c, sc) para busca — `plugins/awesome-chatgpt-search/build_data.py` · `to_compact`
✓ Grava um registro por linha para que a skill use grep em vez de carregar arquivos inteiros no contexto — `plugins/awesome-chatgpt-search/build_data.py` · `write_json`
✓ Nota de estrelas normalizada por escala logarítmica de 0 a 10 — `plugins/awesome-chatgpt-search/build_data.py` · `normalize_stars`
✓ Gera automaticamente a cópia standalone da skill aplicando pares de substituição de texto com verificação de contagem exata — `plugins/awesome-chatgpt-search/build_data.py` · `apply_edits`
✓ Repositório é essencialmente dados e documentação: 62 arquivos, apenas 1 arquivo Python, o resto são JSONs de dados e SKILL.md em Markdown — `awesome-ChatGPT-repositories.json` · `contents`

### thedotmack/awesome-claude-code — descartar

- Código: 171 arquivos, 82 KB; linguagens: py 26 arq.; licença detectada: LICENSE: Creative Commons Legal Code  (modelo: Creative Commons (código dos scripts sem licença de software declarada))
- Serve ao zylos: nada
- Já no plano: não

✓ Automação de submissão de recursos grava linhas em CSV de catálogo — `scripts/add_resource.py` · `append_to_csv`
✓ Gerador de README a partir de categorias em YAML — `scripts/add_category.py` · `CategoryAdder`
✓ Singleton que carrega definições de categorias de um YAML — `scripts/category_utils.py` · `CategoryManager`
✓ Notificação automática de issues em repositórios listados via API do GitHub — `scripts/badge_issue_notification.py` · `BadgeNotification`
✓ Validação de segurança de entrada (anti-injeção HTML/protocolos) antes de criar issues — `scripts/badge_notification_core.py` · `validate_input_safety`
✓ Recurso passivo: coleção de arquivos CLAUDE.md e slash-commands de terceiros, sem lógica própria — `resources/claude.md-files/Basic-Memory/CLAUDE.md` · `CLAUDE.md`
✗ Workflow do GitHub que aprova submissões automaticamente — `.github/workflows/auto-approve-submission.yml` · `auto-approve-submission`

### thomcc/rust-more-asserts — descartar

- Código: 11 arquivos, 13 KB; linguagens: rs 2 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença: UNLICENSE (domínio público) / MIT / Apache-2.0 / CC0 (sem arquivo LICENSE único))
- Serve ao zylos: nada
- Já no plano: não

✓ Fornece macros assert_lt!, assert_gt!, assert_le!, assert_ge! e variantes debug_assert_* que panicam se a comparação de PartialOrd falha — `src/lib.rs` · `assert_lt`
✓ A biblioteca é no_std, dependendo só do core — `src/lib.rs` · `assert_ge`
✓ Macro debug_unreachable! que só panicam quando debug_assertions está ativo — `src/lib.rs` · `debug_unreachable`
✓ Reduz inchaço de código despejando o format+panic em funções #[cold] #[track_caller] — `src/inner.rs` · `assert_failed_impl`
✓ Enum interno com os quatro tipos de comparação suportados — `src/inner.rs` · `AssertType`
✓ Funções de falha genéricas sobre A: Debug e B: Debug para melhorar mensagens de erro — `src/lib.rs` · `assert_failed_msg`
✗ Tem testes próprios, mas nada além de asserções de comparação — `tests/test.rs` · `test.rs`

### trailofbits/solana-lints — descartar

- Código: 205 arquivos, 88 KB; linguagens: rs 46 arq., sh 7 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório)
- Serve ao zylos: nada
- Já no plano: não

✓ Define lints Dylint late-pass que analisam o MIR de funções para detectar chamadas invoke com program_id não verificado — `lints/arbitrary_cpi/src/lib.rs` · `ARBITRARY_CPI`
✓ Implementa fluxo de dados para trás (backward dataflow) sobre blocos básicos do MIR para localizar o bump_seed e checar se ele é restringido — `lints/bump_seed_canonicalization/src/lib.rs` · `BumpSeedCanonicalization`
✓ Detecta fechamento de conta com lamports zerados sem limpar os dados, usando análise de expressões HIR — `lints/insecure_account_close/src/lib.rs` · `InsecureAccountClose`
✓ Usa o parser do Anchor (anchor_syn) para extrair structs de contas e restrições #[account(...)] ao checar owner checks — `lints/missing_owner_check/src/lib.rs` · `MissingOwnerCheck`
✓ Reporta funções que usam AccountInfo sem nenhuma checagem de is_signer e campos de contas que deveriam ser signers — `lints/missing_signer_check/src/lib.rs` · `MissingSignerCheck`
✓ Recomenda Sysvar::get no lugar de from_account_info por eficiência de transação — `lints/sysvar_get/src/lib.rs` · `Sysvar`
✓ Testes de UI via dylint_testing com exemplos insecure/secure por lint — `lints/missing_signer_check/src/lib.rs` · `dylint_testing`
✗ Coleção de paths de APIs do Solana/Anchor usados pelo match_def_path dos lints — `crate/src/paths.rs` · `paths`

### upsonic/upsonic — descartar

- Código: 1084 arquivos, 354 KB; linguagens: py 530 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F14/F15 (governança e aprovação/HITL), F22 (memória semântica), F17 (durabilidade de execuções), F21.4 e F31 (grafos/coordenador), F25/F28 (gateway e provedores)

✓ Classe Agent com HITL por pausas (ExternalExecutionPause, ConfirmationPause, UserInputPause), políticas de segurança por ferramenta e instrumentação OpenTelemetry, tudo em Python — `src/upsonic/agent/agent.py` · `Agent`
✓ Sessão persistente de agente com runs pausados/erro/cancelados e retomada (resumable runs), equivalentes aos mecanismos de durabilidade do zylos — `src/upsonic/session/agent.py` · `AgentSession`
✓ Memória do agente é só JSON em arquivo por hash do agent_id, sem busca semântica — `src/upsonic/memory/memory.py` · `save_agent_memory`
✓ Grafo de tarefas com nós de decisão via LLM ou função, similar aos Fluxos do zylos (F8/F21.4) — `src/upsonic/graph/graph.py` · `DecisionLLM`
✓ Provedor 'gateway' que apenas redireciona para o gateway do Pydantic (base_url fixa do pydantic.dev), não é um gateway de modelos próprio — `src/upsonic/providers/gateway.py` · `gateway_provider`
✓ Visualização de cadeia de runnables em ASCII/Mermaid, recurso de apresentação sem valor para o cockpit — `src/upsonic/uel/graph.py` · `RunnableGraph`
✓ CLI com dispatch O(1) e imports preguiçosos (init/add/install/run), bem mais simples que a CLI do zylos — `src/upsonic/cli/main.py` · `main`

### v-modal/awesome-jev-tools — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório não contém nenhum arquivo de código: a árvore tem só README.md, .gitignore e um markdown de workflow de curadoria — `README.md` · `(nenhum símbolo de código presente)`
✗ Não há linguagens com bytes de código (relatório indica 'nenhuma') e não há arquivo de licença — `.gitignore` · `(nenhum símbolo de código presente)`
✗ O único arquivo além do README e do gitignore é um workflow de curadoria documentado em markdown, não um workflow executável (.yml) — `.github/workflows/curation_skills.md` · `(nenhum símbolo de código presente)`

### yibie/awesome-jev — descartar

- Código: 31 arquivos, 88 KB; linguagens: py 3 arq., sh 2 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Audita tags de entradas do catálogo contra o texto, com regexes de suporte por agente e verificação de cobertura de vocabulário — `scripts/audit-tags.py` · `check_support_coverage`
✓ Gera o README a partir dos arquivos de categorias, com detecção de duplicatas de URL e badges shields.io — `scripts/build-readme.py` · `build_readme`
✓ Propõe tags via um modelo de decisão (TypeSafe/OpenRouter) com thresholds e cache local — `scripts/jev-ray.py` · `build_questions`
✓ Roteiro bash para rebase e merge em lote de PRs de contribuidores, tratando conflitos do README gerado — `scripts/maintainer/merge-prs.sh` · `green_branch_first`
✓ Comenta/atualiza relatório de checks de catálogo em PRs via actions/github-script — `.github/scripts/catalog-checks-comment.js` · `failureBody`
✓ Commits e pushes automáticos de varredura periódica do catálogo — `scripts/commit-and-push.sh` · `run_readme_builder`
✓ Conteúdo do repositório são categorias de links curados (markdown), não software de agente — `categories/verification-guardrails.md` · `Entries`

### yzfly/awesome-context-engineering — descartar

- Código: 18 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: Creative Commons Legal Code  (modelo: Creative Commons (LEGAL CODE), não licença de software)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código (bytes de código: nenhuma), apenas markdown e imagens — `README.md` · `awesome-context-engineering`
✓ Coleção de artigos traduzidos/curados sobre melhores práticas do Claude Code, sem implementação — `docs/claudecode/claude-code-best-practices.md` · `claude-code-best-practices`
✓ Documento de referência externo sobre como contextos falham e como corrigi-los (só texto) — `docs/dbreunig/how-contexts-fail-and-how-to-fix-them.md` · `how-contexts-fail`
✓ Artigo de terceiro sobre engenharia de contexto para agentes (LangChain), curado como doc — `docs/langchain/context-engineering-for-agents.md` · `context-engineering-for-agents`
✓ Lições do Manus sobre engenharia de contexto, também apenas documentação — `docs/manus/Context-Engineering-for-AI-Agents-Lessons-from-Building-Manus.md` · `Context-Engineering-for-AI-Agents`
✗ Regras de contribuição típicas de lista curada, sem testes, CI ou crates — `CONTRIBUTING.md` · `CONTRIBUTING`

### yzfly/yzfly — descartar

- Código: 21 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore contém apenas README.md, LICENSE, .gitignore e uma pasta figs/ com imagens SVG (nenhum arquivo de código) — `README.md` · `yzfly`
✓ Resumo declara 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' — `README.md` · `yzfly`
✓ 21 arquivos no total, tamanho 0 KB de código — `LICENSE` · `MIT`
✗ Pasta figs/ só tem SVGs decorativos (docker.svg, github.svg, terminal.svg etc.), sem qualquer fonte — `figs/terminal.svg` · `terminal`

### 0xmachos/macos-security-tools — indisponível

repositório inexistente ou privado

### account/verify — indisponível

repositório inexistente ou privado

### anthropics/claude-code-review — indisponível

repositório inexistente ou privado

### repos/jqlang — indisponível

repositório inexistente ou privado

### repos/kepano — indisponível

repositório inexistente ou privado

### repos/logancyang — indisponível

repositório inexistente ou privado

### repos/manjunathshiva — indisponível

repositório inexistente ou privado

### repos/seehiong — indisponível

repositório inexistente ou privado

### repos/twentyhq — indisponível

repositório inexistente ou privado

### repos/vmcosta01 — indisponível

repositório inexistente ou privado

### user-attachments/assets — indisponível

repositório inexistente ou privado

### users/ultracontext — indisponível

repositório inexistente ou privado

### your_username/ralph-claude-code — indisponível

repositório inexistente ou privado

### your-username/memoorb — indisponível

repositório inexistente ou privado
