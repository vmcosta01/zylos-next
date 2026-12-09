# Catálogo — lote 075

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 2 · descartar 43 · indisponível 4 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [dave-london/pare](https://github.com/dave-london/pare) | garimpar | Coleção real de servidores MCP em TypeScript que embrulham CLIs (cargo, git, docker, etc.) devolvendo JSON tipado; o padrão de saída estruturada de CLI é reutilizável, mas quase tudo que ele cobre já está no plano do zylos. |
| 2 | [dtolnay/async-trait](https://github.com/dtolnay/async-trait) | garimpar | Macro proc-macro madura que torna traits com async fn dyn-compatíveis (Box<dyn Trait>); não é mecanismo novo a fundo, mas dependência direta para as traits de executor/agente do zylos. |
| 3 | [abdullahmukadam/formscn](https://github.com/abdullahmukadam/formscn) | descartar | Gerador/renderizador de formulários React/Next.js com Zod e shadcn, sem relação com agentes de IA, Rust ou qualquer subsistema do zylos |
| 4 | [aibuildai/ai-build-ai](https://github.com/aibuildai/ai-build-ai) | descartar | Repositório de soluções Python para competições de ML (Kaggle/IOAI) com scripts de download de dados e treino de redes neurais; nada em Rust nem relacionado a agentes de IA, gateway, CLI, cockpit ou qualquer área do zylos. |
| 5 | [alex-pinkus/tree-sitter-swift](https://github.com/alex-pinkus/tree-sitter-swift) | descartar | Parser tree-sitter da linguagem Swift, código real e maduro, mas irrelevante para o zylos (Rust/agentes), e o plano não prevê suporte a Swift. |
| 6 | [andrewrk/node-pend](https://github.com/andrewrk/node-pend) | descartar | Biblioteca JS minúscula de limitação de concorrência/promises pendentes, sem relação com Rust, agentes ou qualquer área do zylos. |
| 7 | [anjos2/recursive-research](https://github.com/anjos2/recursive-research) | descartar | Repositório sem nenhum código real: só 7 arquivos de metadados/docs (marketplace.json, SKILL.md, README), zero bytes de código. |
| 8 | [apple/sourcekit-lsp](https://github.com/apple/sourcekit-lsp) | descartar | LSP em Swift para Swift/Clang/C++; nada do código é reaproveitável em Rust para o zylos além do conceito de integração LSP, que o plano já cobre. |
| 9 | [ashmanroonz/fractal_reality](https://github.com/ashmanroonz/fractal_reality) | descartar | Repositório de teoria pseudocientífica/documentos com scripts Python e JS soltos; nada em Rust, nada do domínio de agentes de IA, sem mecanismo reaproveitável ao zylos. |
| 10 | [astral-sh/ruff-pre-commit](https://github.com/astral-sh/ruff-pre-commit) | descartar | Repositório de empacotamento/mirror do ruff para pre-commit: um único script Python de automação de versão, sem mecanismo reaproveitável ao projeto Rust do zylos. |
| 11 | [axelarnetwork/axelar-core](https://github.com/axelarnetwork/axelar-core) | descartar | Blockchain Cosmos SDK em Go para ponte entre cadeias EVM; nada de agentes de IA, gateway de modelos, MCP, RAG ou qualquer mecanismo reaproveitável ao zylos. |
| 12 | [badoriie/rich-statusline](https://github.com/badoriie/rich-statusline) | descartar | Script bash cosmético de statusline para Claude Code; código real mas sem mecanismo reaproveitável ao zylos, que já cobre status e custos no cockpit. |
| 13 | [baptistearno/typebot.io](https://github.com/baptistearno/typebot.io) | descartar | Plataforma SaaS de construtor de chatbots visual em TypeScript/Next.js com foco em UI de fluxo drag-and-drop, alheia ao núcleo Rust de agentes do zylos e sob licença não copyleft restritiva (FSL). |
| 14 | [benhoepner/national-park](https://github.com/benhoepner/national-park) | descartar | É um repositório de fonte tipográfica (UFO/glyphs, template do googlefonts) sem código relevante para agentes de IA; nada reaproveitável. |
| 15 | [brendanzab/approx](https://github.com/brendanzab/approx) | descartar | Crate utilitário maduro de comparação aproximada de ponto flutuante (macros e derives), sem relação com agentes, gateways, ferramentas ou qualquer mecanismo do zylos. |
| 16 | [brianloveswords/buffer-crc32](https://github.com/brianloveswords/buffer-crc32) | descartar | Biblioteca JS minúscula de CRC32 para Buffer, sem relação com agentes de IA ou Rust; o plano já cobre integridade de forma mais ampla. |
| 17 | [buildersoftio/cortex](https://github.com/buildersoftio/cortex) | descartar | Biblioteca C# de mediator/streams (estilo MediatR) sem qualquer relação com agentes de IA, gateway de modelos ou Rust; é código real, mas nada aplicável ao zylos. |
| 18 | [burntsushi/aho-corasick](https://github.com/burntsushi/aho-corasick) | descartar | Biblioteca madura de busca multi-padrão (Aho-Corasick/SIMD) de qualidade excelente, mas utilitária de terceiros sem relação com agentes de IA; não é candidata a garimpo, apenas dependência direta se precisar de matching de padrões. |
| 19 | [burntsushi/memchr](https://github.com/burntsushi/memchr) | descartar | Biblioteca madura e bem escrita de busca de bytes/substring com SIMD, mas sem mecanismo aproveitável que o plano do zylos não cubra; a categoria DESIGN_E_UI não bate com o conteúdo. |
| 20 | [bytedance/ui-tars-desktop](https://github.com/bytedance/ui-tars-desktop) | descartar | App desktop Electron/TypeScript de agente de GUI (computer use) com automação de navegador via Puppeteer; nada é Rust nem cobre mecanismo que o plano do zylos já não trate em F19/F27/37. |
| 21 | [casbin/casbin](https://github.com/casbin/casbin) | descartar | Casbin é uma biblioteca de autorização (ABAC/RBAC) em Go, sem relação com design/UI nem com os mecanismos de agente do zylos; é código real e maduro, mas fora de escopo. |
| 22 | [cathrynlavery/diagram-design](https://github.com/cathrynlavery/diagram-design) | descartar | Skill/plugin Python de geração de diagramas SVG para hosts de IA (Claude/OpenAI/Codex), sem relação com agentes Rust, gateway, execução sandbox ou qualquer pilar do zylos. |
| 23 | [cesarb/constant_time_eq](https://github.com/cesarb/constant_time_eq) | descartar | Crate minúsculo e maduro de comparação em tempo constante (função única com variantes SIMD/DIT); não é código de agentes nem mecanismo novo — seria no máximo uma dependência de uma linha, não um garimpo. |
| 24 | [chatscope/chat-ui-kit-react](https://github.com/chatscope/chat-ui-kit-react) | descartar | Biblioteca de componentes React de UI de chat, sem mecanismo reaproveitável para o cockpit Leptos do zylos (que já é coberto pelo F23). |
| 25 | [colin-kiegel/rust-derive-builder](https://github.com/colin-kiegel/rust-derive-builder) | descartar | Biblioteca de derive macro para o padrão builder em structs Rust; código real e maduro, mas sem relação com agentes de IA, gateway, sandbox, MCP ou qualquer tema do plano do zylos. |
| 26 | [cometbft/cometbft](https://github.com/cometbft/cometbft) | descartar | Nó de blockchain BFT em Go (consenso, mempool, ABCI, cripto de chaves) sem qualquer relação com agentes de IA, gateway de modelos, sandbox de execução de código ou MCP do zylos. |
| 27 | [cosmos/cosmos-sdk](https://github.com/cosmos/cosmos-sdk) | descartar | Framework Go de blockchain (Cosmos SDK), sem qualquer relação com agentes de IA, gateway de modelos ou Rust; categoria DESIGN_E_UI está errada e nada é reaproveitável ao zylos. |
| 28 | [cryptocorrosion/cryptocorrosion](https://github.com/cryptocorrosion/cryptocorrosion) | descartar | Biblioteca de primitivas criptográficas SIMD (Threefish, BLAKE, Grøstl, JH, Skein, ChaCha) sem qualquer relação com agentes de IA; categoria DESIGN_E_UI não corresponde ao conteúdo. |
| 29 | [crystian/crystools-statusline](https://github.com/crystian/crystools-statusline) | descartar | Plugin de shell (bash+jq) apenas para a statusline do Claude Code e contagem de subagentes para exibição; nada em Rust, nenhum mecanismo que o plano ainda não cubra. |
| 30 | [dammyjay93/interface-design](https://github.com/dammyjay93/interface-design) | descartar | Repositório sem nenhum código: são apenas arquivos Markdown de skill/comandos do Claude e configs de plugin/website, com 0 bytes de código executável. |
| 31 | [dan1d/statusline](https://github.com/dan1d/statusline) | descartar | Statusline em JavaScript só para Claude Code (barra de status do terminal); nada reaproveitável para o Rust do zylos e o plano já cobre interface/status (F19, F23, 37.22). |
| 32 | [deftio/quikchat](https://github.com/deftio/quikchat) | descartar | Biblioteca de widget de chat em JavaScript vanilla para navegardor (DOM/CSS), sem relação com o núcleo Rust de agentes do zylos e sem mecanismo não coberto pelo plano. |
| 33 | [deftio/quikdown](https://github.com/deftio/quikdown) | descartar | Biblioteca JavaScript de conversão Markdown↔HTML para navegador, fora da linguagem (Rust) e sem mecanismo reaproveitável que o plano não cubra. |
| 34 | [derjochenmeyer/claude-code-craft-statusline](https://github.com/derjochenmeyer/claude-code-craft-statusline) | descartar | Script bash único que renderiza a barra de status do Claude Code (modelo, branch, contexto, custo); é cosmético e específico do ecossistema Claude Code, sem mecanismo reaproveitável ao núcleo Rust do zylos |
| 35 | [desmos-labs/desmos](https://github.com/desmos-labs/desmos) | descartar | Blockchain Cosmos SDK em Go para rede social descentralizada (perfis, posts, reações, token factory); nada relacionado a agentes de IA, gateway de modelos, MCP, ACP, RAG, sandbox ou coordenação de agentes do zylos. |
| 36 | [djc/tokio-retry](https://github.com/djc/tokio-retry) | descartar | Biblioteca minúscula e genérica de retry/backoff (2 arquivos Rust, ~16 KB) sem mecanismo novo que o plano não cubra; o uso correto é apenas declarar como dependência, não garimpar código. |
| 37 | [dtolnay/anyhow](https://github.com/dtolnay/anyhow) | descartar | Biblioteca de erro padrão de ecossistema Rust (type-erasure de Error com vtable e backtrace), sem qualquer mecanismo específico de agentes que o plano ainda não cubra; como dependência é óbvia e não é um 'garimpo' de código a assimilar. |
| 38 | [dtolnay/itoa](https://github.com/dtolnay/itoa) | descartar | Micro-crate de formatação de inteiros em decimal, utilitário genérico sem relação com agentes de IA, gateways, sandbox, memória/RAG ou qualquer mecanismo do zylos. |
| 39 | [dtolnay/paste](https://github.com/dtolnay/paste) | descartar | Macro utilitária de proc-macro para colar identificadores em tempo de compilação; código real e sólido, mas utilidade genérica de geração de código sem relação com agentes de IA nem com o plano. |
| 40 | [dtolnay/quote](https://github.com/dtolnay/quote) | descartar | Código real e de alta qualidade, mas é a crate quote de quasi-quoting para macros procedurais em Rust, sem qualquer relação com agentes de IA, gateway, cockpit, sandbox ou coordenador do zylos. |
| 41 | [dtolnay/rustversion](https://github.com/dtolnay/rustversion) | descartar | Crate proc-macro sólido, mas é só compilação condicional por versão do rustc — nada ligado a agentes, gateway, sandbox ou qualquer eixo do zylos. |
| 42 | [dtolnay/ryu](https://github.com/dtolnay/ryu) | descartar | Biblioteca utilitária de conversão float→string (algoritmo Ryū), sem qualquer relação com agentes de IA, gateway, sandbox, RAG ou coordenação; já disponível via ecossistema crates.io e não citada no plano. |
| 43 | [dtolnay/serde-repr](https://github.com/dtolnay/serde-repr) | descartar | Proc-macro minúscula para serializar enums C-like pelo repr numérico; utilitário genérico de serde, sem relação com os mecanismos do zylos já cobertos pelo plano. |
| 44 | [dtolnay/zmij](https://github.com/dtolnay/zmij) | descartar | Biblioteca micro-otimizada de conversão float→string (port do zmij de C++); código real e de alta qualidade, mas utilidade genérica que o zylos já obtém via formatação padrão do Rust e nada no plano exige um dtoa próprio. |
| 45 | [duartp/gloock](https://github.com/duartp/gloock) | descartar | É um repositório de fonte tipográfica (Gloock) do template googlefonts, sem relação com agentes de IA, Rust ou qualquer mecanismo reaproveitável ao zylos. |
| 46 | [afforai/logically](https://github.com/afforai/logically) | indisponível | repositório inexistente ou privado |
| 47 | [awaken7050dev/anti-slop-ui](https://github.com/awaken7050dev/anti-slop-ui) | indisponível | repositório inexistente ou privado |
| 48 | [comfyui/comfyui_diffueraser](https://github.com/comfyui/comfyui_diffueraser) | indisponível | repositório inexistente ou privado |
| 49 | [cubiq/comfyui-sam2](https://github.com/cubiq/comfyui-sam2) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### dave-london/pare — garimpar

- Código: 1576 arquivos, 6 KB; linguagens: ts 524 arq., mjs 2 arq., sh 2 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de converter saída crua de CLI em JSON tipado com diagnósticos estruturados serve de referência para as ferramentas codigo.* e para o catálogo de esquemas sob demanda (25.2, 30.5, 34.21); os esquemas de resposta por CLI podem virar referência de formato. Os servidores em si (TypeScript, MCP externos) não entram no código Rust do zylos.
- Já no plano: 25.2 (eficiência de tokens), 30.5 (declarações geradas dos esquemas), 34.21 (índice de ferramentas com esquema sob demanda), 34.8 (skill a partir de --help), F27A (servidor MCP completo)

✓ Cada servidor é um pacote que cria um servidor MCP nomeado que registra ferramentas de um CLI e devolve JSON tipado com erros de compilador e resultados estruturados — `packages/server-cargo/src/index.ts` · `createServer`
✓ Ferramenta de init que resolve cliente (mapa de clientes), resolve servidores por preset e faz merge na configuração do cliente com backup e modo dry-run — `packages/init/src/index.ts` · `mergeConfig`
✓ Subcomando doctor roteado a partir do init para verificar a configuração, análogo ao zylos-cli doutor — `packages/init/src/index.ts` · `runDoctor`
✓ Servidor genérico de build que agrega tsc, esbuild, vite, webpack e build genérico com diagnósticos de erro estruturados — `packages/server-build/src/index.ts` · `registerAllTools`
✓ Pacote compartilhado com a fábrica de servidores e leitura de versão usada por todos os pacotes de servidor — `packages/server-db/src/index.ts` · `readPackageVersion`
✓ Benchmarks comparando saída de ferramenta com e sem mutação, com metodologia reprodutível e scripts versionados — `benchmarks/v2/scripts/benchmark-v2-mutating.ts` · `benchmark-v2-mutating`
✗ Documentação extensa de esquemas de resposta por ferramenta de CLI (cargo, git, docker, http etc.) com exemplos de resposta — `docs/tool-schemas/cargo/build.md` · `não aplicável (documento, sem símbolo de código)`

### dtolnay/async-trait — garimpar

- Código: 51 arquivos, 39 KB; linguagens: rs 9 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 E MIT (LICENSE-APACHE e LICENSE-MIT presentes))
- Serve ao zylos: Não é código para assimilar, mas dependência quase obrigatória: as traits do zylos (Executor do F17, AgentesExternos do F27.8, AgenteExterno/ACP) precisam de dyn Trait com async fn, e o Rust 1.75 nativo ainda não dá isso. Vale como dependência auditada no deny.toml, não como garimpo de mecanismo.
- Já no plano: não

✓ Expande async fn em traits para métodos que retornam Pin<Box<dyn Future + Send + 'async_trait>> para permitir dyn Trait — `src/lib.rs` · `async_trait`
✓ Trait e impl são parseados em Item::Trait ou Item::Impl e expandidos método a método — `src/parse.rs` · `Item`
✓ transform_sig reescreve a assinatura: remove asyncness, adiciona 'async_trait e bounds Send/Sync inferidos do receiver — `src/expand.rs` · `transform_sig`
✓ Detecta bound Send/Sync já presente nos supertraits para não duplicar — `src/bound.rs` · `has_bound`
✓ Suporta #[async_trait(?Send)] para futuros locais não-threadsafe — `src/args.rs` · `Args`
✓ Coleta lifetimes elididos em receivers e referências e os nomeia 'life0, 'life1... — `src/lifetime.rs` · `CollectLifetimes`
✓ Renomeia self para __self dentro de blocos/macro para evitar conflito — `src/receiver.rs` · `ReplaceSelf`
✓ Suíte extensa de testes de erro de compilação (ui/*.stderr) cobrindo casos de borda — `tests/test.rs` · `executor`

### abdullahmukadam/formscn — descartar

- Código: 324 arquivos, 6 KB; linguagens: tsx 120 arq., ts 92 arq., mjs 2 arq., js 2 arq., jsx 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca que renderiza formulários a partir de esquemas Zod, convertendo esquema em configuração de campos — `packages/form-registry/src/index.ts` · `zodSchemaToFields`
✓ Componente de formulário principal com props de esquema e onSubmit — `packages/form-registry/src/index.ts` · `Form`
✓ Camada de dados Next.js com Drizzle sobre Postgres serverless (Neon), só persistência de formulários — `apps/web/src/db/index.ts` · `db`
✓ Geradores de código de formulário (componente, campos, imports, esquema, lógica de submissão) — `apps/web/src/registry/default/lib/form-generator/generators/fields.ts` · `fields`
✓ Editor de formulários no navegador como aplicativo Next.js, sem backend de agentes — `apps/web/src/components/editor/form-editor.tsx` · `FormEditor`
✓ Resolução de validação via Zod na biblioteca de formulários — `packages/form-registry/src/resolvers/zod.ts` · `zod`
✓ Painéis de marketing/templates do site (hero, features, templates), UI de vitrine — `apps/web/src/components/sections/hero-section.tsx` · `HeroSection`

### aibuildai/ai-build-ai — descartar

- Código: 981 arquivos, 50 KB; linguagens: py 44 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline de treino transdutivo de MTGCN para identificação de genes de câncer em redes biológicas, com PyTorch e PyTorch Geometric — `tasks/cancer-gene-identification/run.py` · `train_instance`
✓ Emissão de tabelas estáticas pré-computadas de clues para tarefa de conceitos do IOAI 2025, sem chamadas de rede no runtime — `tasks/ioai2025/concepts/run.py` · `_sanitize`
✓ Instalador shell que baixa release do GitHub por linha de produto (science, v2.5...) e verifica SHA256SUMS, só Linux x86_64 — `install.sh` · `AIBUILDAI_LINE`
✓ Script para baixar e extrair dataset de competição Kaggle (aerial cactus) com autenticação pela API oficial do Kaggle — `scripts/download_aerial_cactus.py` · `authenticate_kaggle_api`
✓ Manutenção de histórico de downloads dos assets de release agregando observações da API do GitHub e logs de workflow — `scripts/download_history.py` · `harvest_logs`
✓ Avaliador de predições de números EC de proteínas por macro F1 sobre CSVs — `scripts/eval_protein_ec.py` · `macro_f1`
✓ Hiperparâmetros reprodutíveis de detector OOD de difusão anômala (treino, TTA, banco de densidade kNN) — `tasks/anomalous-diffusion-ood-detection/config.py` · `MODELS`
✓ Preparação de dataset de segmentação de feridas por clone sparse do repositório de origem — `scripts/wound_data_preparation.sh` · `REPO_URL`

### alex-pinkus/tree-sitter-swift — descartar

- Código: 93 arquivos, 132 KB; linguagens: sh 7 arq., js 4 arq., swift 2 arq., py 2 arq., c 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: o zylos não analisa código Swift e nenhum item do plano (RAG de código, code mode, LSP em 37.18) menciona Swift. No máximo, a estrutura de gramática tree-sitter é padrão conhecido, sem mecanismo novo a reaproveitar.
- Já no plano: não

✓ Expõe a gramática Swift como LanguageFn para tree-sitter em Rust, com testes de parse embutidos — `bindings/rust/lib.rs` · `LANGUAGE`
✓ Publica consultas de destaque/injeções/locais/tags como constantes de string embutidas — `bindings/rust/lib.rs` · `HIGHLIGHTS_QUERY`
✓ Scanner externo em C mantém estado entre chamadas (contagem de hashes de raw string) com serialize/deserialize — `src/scanner.c` · `tree_sitter_swift_external_scanner_serialize`
✓ Scanner reconhece 34 tokens externos, incluindo operadores sensíveis a espaços e diretivas de compilação — `src/scanner.c` · `TokenType`
✓ Gramática JS de ~89 KB define precedências das expressões Swift e uma longa lista de conflitos GLR — `grammar.js` · `PRECS`
✓ Script de CI mede taxa de parse sobre repositórios conhecidos e falhas conhecidas — `scripts/calculate-parse-rate.sh` · `checkout`
✓ Corpus de testes com snapshots sexpr por construção da linguagem (classes, funções, literais etc.) — `test/corpus/expressions.txt` · `source_file`

### andrewrk/node-pend — descartar

- Código: 5 arquivos, 3 KB; linguagens: js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Exporta um construtor Pend que controla um contador de tarefas pendentes e uma lista de callbacks em espera — `index.js` · `Pend`
✓ Método que enfileira a função se o limite max foi atingido, senão executa imediatamente — `index.js` · `go`
✓ Método que aguarda todas as tarefas terminarem antes de chamar o callback com o erro acumulado — `index.js` · `wait`
✓ Retorna um callback que detecta dupla invocação lançando erro e drena a fila de espera conforme vagas liberam — `index.js` · `pendHold`
✓ Teste que verifica a ordem de execução com limite de concorrência igual a 2 — `test.js` · `testWithMax`
✓ Teste que garante que chamar o callback duas vezes lança erro 'callback called twice' — `test.js` · `testCallbackTwice`
✓ Teste que permite segurar uma vaga manualmente sem submeter função — `test.js` · `testHoldFn`

### anjos2/recursive-research — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Nenhum bytes de código em nenhuma linguagem (resumo: 'Linguagens: nenhuma') — `README.md` · `README.md`
✗ Árvore contém apenas JSON de plugin Claude, .gitignore, LICENSE e arquivos Markdown — nenhum arquivo-fonte — `plugins/recursive-research/.claude-plugin/plugin.json` · `plugin.json`
✗ O único conteúdo executável é um skill em Markdown, não código — `plugins/recursive-research/skills/recursive-research/SKILL.md` · `SKILL.md`

### apple/sourcekit-lsp — descartar

- Código: 559 arquivos, 155 KB; linguagens: swift 346 arq., h 4 arq., c 3 arq., py 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Apenas como referência conceitual para o item 37.18 (inteligência de código via LSP): como estruturar integração com servidores de build e indexação em segundo plano. O código em si é Swift, ligado ao toolchain da Apple, e não pode ser reaproveitado em Rust.
- Já no plano: 37.18 (inteligência de código via LSP, F37)

✓ Servidor LSP executável com produtos de biblioteca e plugin dinâmico, escrito em Swift — `Package.swift` · `sourcekit-lsp`
✓ Integração com servidores de build (BSP, SwiftPM, compilação.json) adaptando mensagens BSP para build servers internos/externos — `Sources/BuildServerIntegration/BuildServerManager.swift` · `BuildServerAdapter`
✓ Hooks injetáveis para atrasar/tratar requisições e injetar build server em execução in-process — `Sources/BuildServerIntegration/BuildServerHooks.swift` · `BuildServerHooks`
✓ Índice semântico em segundo plano com agendador de tarefas e rastreio de atualidade — `Sources/SemanticIndex/SemanticIndexManager.swift` · `SemanticIndexManager`
✓ Pontuação de autocompletar composta por componentes semânticos e de texto com serialização binária própria — `Sources/CompletionScoring/Text/MatchCollator.swift` · `MatchCollator`
✓ Protocolo de delegate do build server para notificar mudanças de configurações e dependências de arquivos — `Sources/BuildServerIntegration/BuildServerManagerDelegate.swift` · `BuildServerManagerDelegate`
✓ Utilidades reutilizáveis genéricas (LRU cache, debouncer, line table) independentes de LSP — `Sources/SKUtilities/LRUCache.swift` · `LRUCache`
✗ Rastreador de dependência de mensagens que classifica requisições/notificações como stateChange, stateRead ou taskProgress para paralelismo — `Sources/BuildServerMessageDependencyTracker.swift` · `BuildServerMessageDependencyTracker`

### ashmanroonz/fractal_reality — descartar

- Código: 1689 arquivos, 195 KB; linguagens: py 196 arq., js 11 arq., jsx 2 arq., sh 2 arq.; licença detectada: LICENSE: # Steelman License — Permissive Edition (SML-P-2.0)  (modelo: Steelman License — Permissive Edition (SML-P-2.0))
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Flask com chat via SSE, endpoints /api/chat, /api/status e hot-reload de módulos Python por patch de métodos em instâncias vivas — `consciousness_engine/server.py` · `_hot_reload_module`
✓ Motor em Python que simula dois laços asyncio (campo infinito e operador) trocando States por filas — `Path_of_Learning/consciousness_engine/core.py` · `InfiniteFieldLoop`
✓ Fórum em Cloudflare Worker com OAuth (Google/Discord/Facebook/Apple), sessões e moderação em D1 — `forum/src/index.js` · `sessionUserId`
✓ Protótipo de jogo social em React com telas e medidores de virtude — `circumpunct_app_concept.jsx` · `CircumpunctSymbol`
✓ Script numérico com testes pseudo-científicos (Riemann, 3-SAT, DPLL) — `close_the_gaps.py` · `riemann_triple_closure`
✓ Vastamente dominado por Markdown de teoria (1689 arquivos, ~195 KB de código entre ~196 arquivos Python e 11 JS) — `Path_of_Learning/Circumpunct/README.md` · `System_Primatives`
✓ Scripts de pseudo-treinamento com heartbeat e checkpoint manual — `consciousness_engine/server.py` · `heartbeat_control`

### astral-sh/ruff-pre-commit — descartar

- Código: 12 arquivos, 3 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT e Apache-2.0 (LICENSE-MIT e LICENSE-APACHE))
- Serve ao zylos: nada
- Já no plano: não

✓ Script que consulta o PyPI para listar todas as versões do ruff — `mirror.py` · `get_all_versions`
✓ Lê a dependência 'ruff' do pyproject.toml e extrai a versão exata do especificador '==' — `mirror.py` · `get_current_version`
✓ Reescreve pyproject.toml e README.md via regex para fixar a nova versão do ruff — `mirror.py` · `process_version`
✓ Automatiza commit e tag 'v{versão}' com subprocess quando há mudança — `mirror.py` · `main`
✓ Configuração de cliente HTTP com certificados do certifi — `mirror.py` · `urllib3.PoolManager`
✓ Configuração PEP 723 do script com dependências pinadas (certifi, packaging, urllib3) — `mirror.py` · `requires-python`
✗ Projeto tem dois arquivos de licença, mas nenhum código relevante além do mirror — `LICENSE-MIT` · `LICENSE-MIT`

### axelarnetwork/axelar-core — descartar

- Código: 1248 arquivos, 83 KB; linguagens: go 486 arq., sh 8 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Aplicação Cosmos que monta keepers de módulos de blockchain (staking, gov, IBC, EVM, multisig, voto, snapshot) num BaseApp CometBFT — `app/app.go` · `NewAxelarApp`
✓ Registro genérico de keepers com busca reflexiva por tipo, sem relação com agentes — `app/keepers.go` · `GetKeeper`
✓ Binário de nó de blockchain via cobra, com geração de documentação Markdown dos comandos CLI — `cmd/axelard/main.go` · `genTOC`
✓ Handlers de upgrade de cadeia com migração de stores on-chain e seed de parâmetros do módulo feepolicy — `app/upgrades.go` · `v15UpgradeHandler`
✓ Camada de mensagens wasm com ante handlers, blacklist de tipos de msg e plugins de consulta Nexus — `app/wasm.go` · `MsgTypeBlacklistMessenger`
✓ Gerenciador de módulos que filtra módulos por nome ao registrar serviços — `app/module_manager.go` · `FilteredModuleManager`
✓ Configuração de prefixos bech32 do endereço da rede — `app/prefix.go` · `SetConfig`

### badoriie/rich-statusline — descartar

- Código: 14 arquivos, 15 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de essencial. No máximo a ideia de exibir uso de contexto, custo e cache na barra de status do CLI (item 37.22 de acabamento de interface), mas o plano já cobre barra de status e métricas de custo.
- Já no plano: 37.22 (barra de status), 25.2/37.7 (eficiência de tokens e custo), 23.9 (rastro visual)

✓ Lê JSON via stdin e extrai campos de contexto, custo e limites com jq — `scripts/statusline-command.sh` · `jq -r`
✓ Classifica cor por percentual (verde <50, amarelo <80, vermelho >=80) — `scripts/statusline-command.sh` · `pct_color`
✓ Formata contagem de tokens em notação compacta (388, 8.5k, 1.2M) — `scripts/statusline-command.sh` · `fmt_tokens`
✓ Acumula economia de cache por sessão em arquivos sob $HOME/.claude/cache_savings — `scripts/statusline-command.sh` · `savings_dir`
✓ Acumula custo total da sessão em arquivos sob $HOME/.claude/costs — `scripts/statusline-command.sh` · `costs_dir`
✓ Mostra branch git e indicador de alterações não commitadas — `scripts/statusline-command.sh` · `git_seg`
✓ Avisa em vermelho para rodar /compact quando o contexto passa de 85% — `scripts/statusline-command.sh` · `ctx_part`

### baptistearno/typebot.io — descartar

- Código: 4318 arquivos, 52 KB; linguagens: ts 1161 arq., tsx 895 arq., php 12 arq., sh 4 arq., mjs 3 arq.; licença detectada: LICENSE: # Functional Source License, Version 1.1, Apache 2.0 Future License  (modelo: Functional Source License 1.1 (Apache 2.0 Future License) — uso restrito a fins não concorrentes, não é licença de código aberto)
- Serve ao zylos: nada
- Já no plano: não

✓ Validação tipada de variáveis de ambiente com zod e @t3-oss/env-nextjs, incluindo listas de hosts permitidos para SSRF e palavras-chave de risco — `packages/env/src/index.ts` · `SSRF_ALLOWED_HOSTS`
✓ Cliente de banco Prisma global com adapter criado a partir de DATABASE_URL (Postgres/MySQL) — `packages/prisma/src/index.ts` · `createPrismaAdapter`
✓ Store de sessão em memória por sessão usando isolated-vm, com contadores, hash anterior e limpeza de stores com mais de 3 dias — `packages/runtime-session-store/src/index.ts` · `SessionStore`
✓ Configuração de serviço via Effect (Config/Layer) para cliente e servidor RPC de workflows com segredo redigido — `packages/config/src/index.ts` · `WorkflowsRpcClientConfig`
✓ CLI de scripts internos com opções --flag, confirmação explícita obrigatória e detecção de TTY/CI — `packages/scripts/src/cli.ts` · `confirmAction`
✓ Catálogo de templates de chatbot definido como dados tipados (casos de uso, features, destaques) — `packages/templates/src/index.ts` · `TemplateDefinition`
✓ Construtor web Next.js com features organizadas por domínio (blocos de input, integrações como Google Sheets e HTTP request) — `apps/builder/src/features/blocks/integrations/httpRequest/api/handleTestHttpRequest.ts` · `handleTestHttpRequest`

### benhoepner/national-park — descartar

- Código: 2083 arquivos, 9 KB; linguagens: py 3 arq.; licença detectada: sem arquivo de licença (modelo: OFL.txt (SIL Open Font License) para a fonte; sem LICENSE de software)
- Serve ao zylos: nada
- Já no plano: não

✓ O único código Python relevante gera imagem de divulgação da fonte com drawbot/fontTools — `documentation/image1.py` · `draw_main_text`
✓ Script de primeira execução que reescreve README e OFL com a URL do repositório — `scripts/first-run.py` · `repo_url`
✓ Parser YAML mínimo que extrai nome de família e fontes de config.yaml — `scripts/read-config.py` · `sources`
✓ Licença OFL presente como texto da fonte, não há arquivo de licença de software — `OFL.txt` · `OFL`
✗ A maioria dos 2083 arquivos são glifos de fonte em formato UFO — `documentation/Legacy-UFO/UFO/National Park -Regular.ufo/glyphs/A_.glif` · `A_`
✗ Build da fonte via workflow de CI do template de fontes — `.github/workflows/build.yaml` · `build.yaml`

### brendanzab/approx — descartar

- Código: 30 arquivos, 77 KB; linguagens: rs 10 arq.; licença detectada: sem arquivo de licença (modelo: MIT OU Apache-2.0 (arquivos LICENSE-APACHE e LICENSE-MIT na raiz))
- Serve ao zylos: Nada. É uma biblioteca genérica de teste de igualdade aproximada de floats; no máximo seria dependência trivial em testes de benchmarks numéricos, o que o plano não precisa.
- Já no plano: não

✓ Crate no_std que exporta os traits de comparação aproximada AbsDiffEq, RelativeEq e UlpsEq com macros assert_*_eq/ne — `approx/src/lib.rs` · `AbsDiffEq`
✓ Struct de parâmetros de comparação absoluta com epsilon configurável e método eq — `approx/src/lib.rs` · `AbsDiff`
✓ Macro crate que gera implementações dos traits via syn/quote a partir de struct ou enum — `approx-derive/src/abs_diff_eq.rs` · `AbsDiffEqParser`
✓ Parser de argumentos de campo do derive: skip, equal, cast_field, cast_value, map, static_epsilon, into_iter — `approx-derive/src/args_parsing.rs` · `FieldArgs`
✓ Representação base de struct/enum analisada para gerar os derives, com campos e args — `approx-derive/src/base_types.rs` · `BaseType`
✓ Geração de código para comparação relativa campo a campo com where clause para generics — `approx-derive/src/rel_diff_eq.rs` · `implement_derive_rel_diff_eq`
✓ Implementação customizada documentada para tipos genéricos como Complex<T> nas doctests — `approx/src/lib.rs` · `UlpsEq`

### brianloveswords/buffer-crc32 — descartar

- Código: 11 arquivos, 4 KB; linguagens: js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada: é uma biblioteca JavaScript de checksum CRC32 para Buffer, sem mecanismo de agentes, gateway ou sandbox. O zylos em Rust usaria crates de CRC (ex.: crc32fast) para integridade de dados, não este código.
- Já no plano: não

✓ Implementa CRC32 com tabela pré-computada em Int32Array e função interna que combina o CRC anterior com o buffer — `index.js` · `_crc32`
✓ Expõe uma função principal que escreve o resultado como inteiro big-endian de 4 bytes num Buffer — `index.js` · `crc32`
✓ Oferece variantes assinada e não-assinada (>>> 0) do mesmo cálculo — `index.js` · `crc32.signed`
✓ Normaliza entrada aceitando Buffer, número (aloca zeros) ou string (converte via Buffer.from) e lança erro para outros tipos — `index.js` · `ensureBuffer`
✓ Serializa o inteiro do CRC em Buffer de 4 bytes com writeInt32BE — `index.js` · `bufferizeInt`
✓ Tabela de CRC com os 256 valores padrão do polinômio 0xEDB88320 em constante de módulo — `index.js` · `CRC_TABLE`
✓ Publica via CommonJS (module.exports) como biblioteca npm, com declarações de tipo e teste próprio — `index.js` · `module.exports`

### buildersoftio/cortex — descartar

- Código: 491 arquivos, 16 KB; linguagens: cs 306 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa mediador com pipeline de behaviors para comandos, consultas e notificações, em C# — `src/Cortex.Mediator/Mediator.cs` · `IMediator`
✓ Behavior de validação de comandos via FluentValidation que lança ValidationException com erros agrupados por propriedade — `src/Cortex.Mediator.Behaviors.FluentValidation/ValidationCommandBehavior.cs` · `ValidationCommandBehavior`
✓ Behavior transacional que envolve comando em TransactionScope ou contexto customizado com commit/rollback — `src/Cortex.Mediator.Behaviors.Transactional/TransactionalCommandBehavior.cs` · `TransactionalCommandBehavior`
✓ Operadores de sink/source para Kafka com serializadores e desserializadores JSON/Protobuf/Base64 — `src/Cortex.Streams.Kafka/KafkaSinkOperator.cs` · `KafkaSinkOperator`
✓ State stores chave-valor para múltiplos bancos (SQLite, Postgres, Mongo, RocksDB, DuckDb etc.) — `src/Cortex.States.SQLite/SqliteKeyValueStateStore.cs` · `SqliteKeyValueStateStore`
✓ Serializador/desserializador YAML próprio com parser, scanner e convenções de nomenclatura — `src/Cortex.Serialization.Yaml/Parser/Parser.cs` · `Parser`
✓ Ponte que emite comandos/notificações do mediador para streams — `src/Cortex.Streams.Mediator/Behaviors/StreamEmittingCommandBehavior.cs` · `StreamEmittingCommandBehavior`
✗ CDC sources para SQL Server, Postgres e Mongo como operadores de stream — `src/Cortex.Streams.PostgreSQL/PostgresCDCSourceOperator.cs` · `PostgresCDCSourceOperator`

### burntsushi/aho-corasick — descartar

- Código: 122 arquivos, 36 KB; linguagens: rs 40 arq.; licença detectada: MIT (modelo: MIT / Unlicense (dupla licença))
- Serve ao zylos: Nada diretamente ao zylos como projeto a assimilar; no máximo seria dependência crate de terceiros para busca de padrões literais (ex.: filtro de conteúdo sensível no item 35.7 ou detector de injeção do 14.7), mas isso é escolha de dependência, não garimpo de código.
- Já no plano: não

✓ Implementa autômato de Aho-Corasick com busca de múltiplos padrões em tempo linear via API `AhoCorasick` com `find_iter` e `try_stream_replace_all` para busca/substituição em stream — `src/lib.rs` · `AhoCorasick`
✓ Oferece três implementações de autômato (DFA e NFAs contíguo/não contíguo) com trade-offs documentados de memória vs. velocidade de construção — `src/nfa/mod.rs` · `contiguous`
✓ Submódulo `packed` fornece busca vetorial SIMD (Teddy/Rabin-Karp) para pequeno número de padrões, usada automaticamente como prefilter — `src/packed/mod.rs` · `Searcher`
✓ Suporta semânticas de casamento leftmost-first e leftmost-longest configuráveis via `MatchKind` no builder — `src/lib.rs` · `MatchKind`
✓ Funciona sem std (`#![no_std]`) com features `std`, `perf-literal` e `logging` controlando dependências — `src/lib.rs` · `AhoCorasickBuilder`
✓ Binário de debug mede uso de heap do autômato (`memory_usage`), tempos de construção e contagem de matches sobre haystack mapeado com mmap — `aho-corasick-debug/main.rs` · `Args`
✓ Infra de benchmarks própria com definições TOML, motores comparativos (memchr, daachorse, jetscii) e harness KLV em stdin — `benchmarks/shared/lib.rs` · `Benchmark`
✓ Suíte de testes verifica garantias Send/Sync/UnwindSafe dos tipos públicos, incluindo iteradores do `automaton` e do `packed` — `src/lib.rs` · `oibits_main`

### burntsushi/memchr — descartar

- Código: 184 arquivos, 67 KB; linguagens: rs 56 arq.; licença detectada: MIT (modelo: MIT (e UNLICENSE dual) — permissiva)
- Serve ao zylos: Nada diretamente: o zylos não precisa de busca de bytes de alta performance própria; no máximo já é dependência transitiva para busca textual. Os algoritmos (two-way, rabinkarp, packed pair) já estão na biblioteca padrão/ecossistema e não cobrem lacuna do plano.
- Já no plano: não

✓ Fornece rotinas otimizadas de busca de 1, 2 ou 3 bytes em &[u8], para frente e para trás, com iteradores e tipos públicos — `src/lib.rs` · `memchr3_iter`
✓ Submódulo memmem implementa busca de substring em bytes arbitrários com garantia de tempo linear O(needle + haystack) e escolha de algoritmo por tamanho (rabinkarp abaixo de 64 bytes) — `src/memmem/mod.rs` · `find_iter`
✓ Implementa o prefilter 'packed pair' que escolhe os dois bytes mais raros da agulha via ranking heurístico de frequência para filtrar candidatos — `src/arch/all/packedpair/mod.rs` · `HeuristicFrequencyRank`
✓ Rotinas de comparação memcmp otimizadas para latência em agulhas curtas, com cargas não alinhadas de 4/2/1 bytes — `src/arch/all/mod.rs` · `is_equal_raw`
✓ Rotinas genéricas especializadas por arquitetura (x86_64 AVX2/SSE2, aarch64 NEON, wasm32 simd128), crate no_std com detecção de CPU em runtime pela feature std — `src/arch/mod.rs` · `generic`
✓ Benchmarks comparando contra engines rivais (jetscii, bytecount, std, stringzilla) sobre palheiros grandes reais com resultados registrados por alvo — `benchmarks/shared/lib.rs` · `Benchmark`
✗ Alvos de fuzz para memchr/memmem/memrchr cobrindo as direções e contagens de agulha — `fuzz/fuzz_targets/memrmem.rs` · `memrmem`

### bytedance/ui-tars-desktop — descartar

- Código: 2504 arquivos, 32 KB; linguagens: ts 856 arq., tsx 248 arq., js 10 arq., cjs 2 arq., mjs 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: F19 (desktop), 27.16/37.16 (cliente MCP completo), 34.24 (navegador/página como árvore de acessibilidade), 34.13 (desktop/daemon)

✓ Cliente MCP genérico que ativa servidores stdio, SSE e streamable-http com filtros allowlist/blocklist de ferramentas por minimatch — `packages/agent-infra/mcp-client/src/index.ts` · `MCPClient`
✓ Biblioteca de automação de navegador baseada em puppeteer-core com detecção de navegadores instalados e variantes local/remota — `packages/agent-infra/browser/src/index.ts` · `LocalBrowser`
✓ Exporta agente de browser-use com construção de árvore de DOM e seletores para o agente clicar — `packages/agent-infra/browser-use/src/index.ts` · `getBuildDomTreeScript`
✓ App Electron com rotas IPC de agente, permissão, tela e janela no processo main — `apps/ui-tars/src/main/ipcRoutes/permission.ts` · `permission`
✓ Overlay de marcação de tela (set-of-marks) para o agente visual apontar elementos — `apps/ui-tars/src/main/shared/setOfMarks.ts` · `setOfMarks`
✓ SDK do modelo UI-TARS com operador de ações (coords de tela, captura) e conversão de mensagens OpenAI — `packages/ui-tars/sdk/src/core.ts` · `parseBoxToScreenCoords`
✓ Scaffolder de novos projetos de MCP Server por template (tipo create-vite), sem relação com agentes — `packages/agent-infra/create-new-mcp/src/index.ts` · `init`

### casbin/casbin — descartar

- Código: 340 arquivos, 110 KB; linguagens: go 74 arq., js 2 arq., py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada relevante direto: o zylos já cobre governança, aprovação, egress e políticas declarativas (F14, F15, 32.8) com mecanismos próprios; no máximo a ideia de 'detector de ciclos no grafo de papéis' poderia inspirar um cheque de consistência de permissões, mas o plano não tem RBAC de papéis para checar.
- Já no plano: não

✓ Motor de autorização genérico que avalia modelos de política (conf) contra regras carregadas de arquivo ou adapter — `enforcer.go` · `Enforcer`
✓ Cache de decisões de Enforce com invalidação por versão de política — `enforcer_cached.go` · `CachedEnforcer`
✓ API de explicação de decisões via LLM compatível com OpenAI (chamada HTTP de chat completions) — `ai_api.go` · `Explain`
✓ Detector plugável de problemas no grafo de papéis RBAC executado ao carregar políticas — `enforcer.go` · `RunDetections`
✓ Interface completa de operações de política com contexto — `enforcer_context_interface.go` · `IEnforcerContext`
✓ Suíte de conformidade com dezenas de modelos/papéis de política (rbac, domains, deny, priority, rebac, keymatch) em JSON — `conformance/cases/rbac_with_domains.json` · `rbac_with_domains`
✓ Camada de persistência plugável com adapters filtrados e em lote — `persist/adapter.go` · `Adapter`

### cathrynlavery/diagram-design — descartar

- Código: 823 arquivos, 138 KB; linguagens: py 135 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Constrói ZIP de skill para o Claude Desktop respeitando limites do host (200 arquivos, 30 MiB, frontmatter name/description) a partir do índice git — `scripts/build-claude-skill-zip.py` · `include_skill_path`
✓ Empacota plugin no formato Codex para o diretório da OpenAI validando limites de listagem — `scripts/build-openai-plugin-zip.py` · `build-openai-plugin-zip`
✓ Projeta geometria 2:1 dimetrica (iso(x,y,z)) e gera SVG de prismas com peles light/dark — `scripts/axonometry.py` · `Proj`
✓ Ordena caixas por profundidade (ordenação topológica de trás para frente) para pintar um plano axonométrico — `scripts/build-axonometric-plan-examples.py` · `depth_sort`
✓ Baixa e normaliza ícones de Tabler, Simple Icons, log-z e Devicon para viewBox 24x24 com currentColor — `scripts/build-icons.py` · `normalize_tabler`
✓ Verificadores reimplementam a projeção e revalidam silhuetas/pintura dos exemplos gerados (build --check contra arquivos desatualizados) — `scripts/build-exploded-examples.py` · `explode`
✓ Lê frontmatter YAML sem biblioteca externa, com blocos escalares e detecção de formas não interpretáveis — `scripts/build-claude-skill-zip.py` · `parse_frontmatter`

### cesarb/constant_time_eq — descartar

- Código: 21 arquivos, 40 KB; linguagens: rs 8 arq.; licença detectada: sem arquivo de licença (modelo: Triple licença: LICENSE-APACHE, LICENSE-MIT0 e LICENSE-CC0 (sem arquivo LICENSE único))
- Serve ao zylos: Muito pouco: poderia ser apenas dependência para comparar tokens/chaves de API sem vazamento de timing (ex. no verificador de recibo HMAC do 35.1 ou na checagem de chaves do cofre). Não traz arquitetura, mecanismo de agente ou código assimilável além da função de comparação.
- Já no plano: não

✓ Expõe comparação de bytes em tempo constante com variantes para slices, arrays genéricos e tamanhos fixos (16/32/64 bytes) — `src/lib.rs` · `constant_time_eq`
✓ Implementação genérica que faz SIMD em registradores de propósito geral e usa asm para esconder valores do otimizador e impedir saída antecipada do loop — `src/generic.rs` · `optimizer_hide`
✓ Implementação SSE2/AVX que compara vetores de 128 bits ocultos do compilador via assembly inline — `src/sse2.rs` · `cmpeq_epi8`
✓ Implementação NEON equivalente para aarch64, também com instruções ocultas por assembly — `src/neon.rs` · `vceqq_u8_hide`
✓ Ativa o modo de hardware Data Independent Timing (FEAT_DIT/FEAT_SB) do aarch64 ao redor da comparação, restaurando o estado com um guard de Drop — `src/dit.rs` · `with_dit`
✓ Teste que conta instruções geradas para verificar que o optimizer_hide realmente impede constant folding — `tests/count_instructions.rs` · `count_instructions`
✓ Benchmarks criterion para os tamanhos de 8 a 128 bytes e slices de até 64 KiB — `benches/bench.rs` · `bench_array`

### chatscope/chat-ui-kit-react — descartar

- Código: 120 arquivos, 4 KB; linguagens: jsx 49 arq., js 35 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — os componentes são React/JSX, enquanto o cockpit do zylos é Leptos (Rust/WASM); no máximo serviria de referência visual, mas o F23 já cobre o redesign do cockpit.
- Já no plano: F23 (23.3, 23.5, 23.6) — cockpit sem casca já cobre interface do chat; nada além disso

✓ Exporta componentes de chat prontos (Avatar, ChatContainer, MessageList, MessageInput, TypingIndicator etc.) como biblioteca React — `src/components/index.js` · `ChatContainer`
✓ Expõe um conjunto de botões de chat (SendButton, AttachmentButton, VoiceCallButton, VideoCallButton etc.) como submódulo de botões — `src/components/Buttons/index.js` · `SendButton`
✓ Componente principal de layout de chat exportado publicamente pela biblioteca — `src/components/index.js` · `MainContainer`
✓ Componente de lista de conversas exportado na superfície pública do pacote — `src/components/index.js` · `ConversationList`
✓ Componente de indicador de digitação exportado pela biblioteca — `src/components/index.js` · `TypingIndicator`
✓ Componente de agrupamento de mensagens exportado pela biblioteca — `src/components/index.js` · `MessageGroup`

### colin-kiegel/rust-derive-builder — descartar

- Código: 117 arquivos, 31 KB; linguagens: rs 18 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: Dual licença MIT e Apache-2.0 (LICENSE-MIT e LICENSE-APACHE presentes nos três crates))
- Serve ao zylos: Nada diretamente. No máximo, como dependência genérica de ergonomia para construir structs de configuração no gateway ou CLI, o que é preferência estética e não cobre nenhuma lacuna do plano.
- Já no plano: não

✓ Gera um struct `FooBuilder` com setters para todos os campos e método `build()` que retorna Result quando há campo não inicializado — `derive_builder/src/lib.rs` · `LoremBuilder`
✓ Ponto de entrada da proc-macro é um `#[proc_macro_derive(Builder)]` que delega ao núcleo via `builder_for_struct` — `derive_builder_macro/src/lib.rs` · `derive`
✓ O núcleo converte `syn::DeriveInput` em TokenStream aplicando opções analisadas com darling (`Options::from_derive_input`) — `derive_builder_core/src/lib.rs` · `builder_for_struct`
✓ Erro de runtime quando campo obrigatório não foi preenchido no build, com nome do primeiro campo faltante — `derive_builder/src/error.rs` · `UninitializedFieldError`
✓ Suporta setters genéricos sobre Into, fallible (try_setter), cada-item para coleções (each), strip_option, visibilidade e renome de setter — `derive_builder/src/lib.rs` · `try_setter`
✓ Suporte explícito a no_std e no_alloc, com crates de teste dedicados que usam `#[builder(no_std)]` — `derive_builder_no_std_tests/src/lib.rs` · `build_foo_ok`
✓ Suíte extensa de testes compile-fail com arquivos .stderr esperados para casos como vis conflitante e campos privados — `derive_builder/tests/compile-fail/private_fields.stderr` · `private_fields`
✓ Três crates publicados em ordem dependente (core, macro, facade) com script de deploy que aguarda disponibilidade no crates.io — `dev/deploy.sh` · `main`

### cometbft/cometbft — descartar

- Código: 1648 arquivos, 18 KB; linguagens: go 427 arq., sh 10 arq., py 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa consenso BFT com estados de round/votes e WAL para recuperação de consenso — `consensus/state.go` · `RoundState`
✓ Sincronização de blocos via reactor com pool adaptativo de peers — `blocksync/reactor_adaptive.go` · `Reactor`
✓ Servidor ABCI que despacha aplicação por transporte socket ou gRPC — `abci/server/server.go` · `NewServer`
✓ Pool de workers autoescalável com fila de prioridade para processamento concorrente de mensagens — `internal/autopool/pool.go` · `Pool`
✓ CLI do nó com subcomandos de replay, rollback, compactação e debug — `cmd/cometbft/main.go` · `RootCmd`
✓ Assinatura com Ed25519 e primitivas de cifra (XChaCha20-Poly1305, BLS12-381, ML-DSA-65) — `crypto/ed25519/ed25519.go` · `GenPrivKey`
✓ Servidor de chave privada do validador via socket unix/tcp — `cmd/priv_val_server/main.go` · `NewSignerServer`
✓ Provas de Merkle (RFC 6962) para verificação de estado — `crypto/merkle/proof.go` · `Proof`

### cosmos/cosmos-sdk — descartar

- Código: 4289 arquivos, 66 KB; linguagens: go 1654 arq., h 51 arq., sh 23 arq., c 14 arq., java 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ BaseApp executa blocos ABCI com routers gRPC de query e de mensagens, ciclo BeginBlock/EndBlock/PreBlocker de blockchain — `baseapp/baseapp.go` · `BaseApp`
✓ Runtime monta aplicação declarativa via ModuleManager registrando AppModule com codecs proto e amino — `runtime/app.go` · `RegisterModules`
✓ CLI cobra lê flags persistentes de chaveiro, nó RPC e gRPC para montar ClientContext de transações blockchain — `client/cmd.go` · `ReadPersistentCommandFlags`
✓ App de exemplo que compõe keepers de staking, banco, gov e mint — módulos de cadeia de blocos, não de agentes — `simapp/app.go` · `NewSimApp`
✓ Comando de debug decodifica chaves públicas ed25519/secp256k1 e endereços bech32 de blockchain — `client/debug/main.go` · `PubkeyCmd`
✓ Comando de poda apaga versões antigas do multistore IAVL do estado da cadeia — `client/pruning/main.go` · `Cmd`
✓ Serviço de query apenas expõe a Config da aplicação via gRPC — `runtime/services/app.go` · `AppQueryService`

### cryptocorrosion/cryptocorrosion — descartar

- Código: 111 arquivos, 45 KB; linguagens: rs 33 arq., sh 5 arq., ps1 1 arq.; licença detectada: sem arquivo de licença (modelo: Dupla LICENSE-APACHE / LICENSE-MIT nos subcrates; sem arquivo de licença na raiz do workspace)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa a cifra de bloco Threefish256/512/1024 com macro que gera encrypt_block e decrypt_block a partir de round constants e permutações — `block-ciphers/threefish/src/lib.rs` · `Threefish256`
✓ Implementa BLAKE 224/256/384/512 com despacho SIMD por máquina (u32x4/u64x4) e compressor gerado por macro — `hashes/blake/src/lib.rs` · `round64`
✓ Implementa Grøstl otimizado para x86-64 com SSE2/SSSE3/AES, com compressores Compressor512 e Compressor1024 — `hashes/groestl/src/lib.rs` · `Compressor512`
✓ Implementa o hash JH 224/256/384/512 sobre um compressor único com padding Iso7816 — `hashes/jh/src/lib.rs` · `define_hasher`
✓ Implementa Skein sobre Threefish com union Block<N> e flags de tweaking T1_FLAG_FIRST/T1_FLAG_FINAL — `hashes/skein/src/lib.rs` · `process_block`
✓ Fornece ChaCha8/12/20 e variantes XChaCha/Ietf em Rust puro com backend SIMD opcional pela feature rustcrypto_api — `stream-ciphers/chacha/src/lib.rs` · `ChaCha20`
✓ Biblioteca de utilitários SIMD com detecção de feature em tempo de execução (AVX2/SSE2) e fallback genérico portátil — `utils-simd/ppv-lite86/src/lib.rs` · `vec256_storage`

### crystian/crystools-statusline — descartar

- Código: 14 arquivos, 20 KB; linguagens: sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada essencial: é puramente cosmético para o Claude Code. A ideia de acompanhar subagentes via eventos de hook já está coberta de forma mais robusta no plano.
- Já no plano: 37.3 (ganchos do laço do agente), 37.13/37.14 (subagentes e monitor de processos), 23.9 (rastro visual)

✓ Statusline powerline de 2-3 linhas que desenha barras de contexto, limite de taxa de 5h, custo, cache e spinner via códigos ANSI de cor RGB. — `scripts/statusline-command.sh` · `seg`
✓ Função que acumula o texto de saída por segmento e uma função de fechamento de segmento (que não faz nada) controlam o desenho da linha. — `scripts/statusline-command.sh` · `close_seg`
✓ Lê branch Git direto de .git/HEAD (inclusive worktrees com 'gitdir:') sem executar o comando git, e sanitiza o texto do branch para evitar injeção via %b. — `scripts/statusline-command.sh` · `branch`
✓ Hook que registra início/fim de subagentes (evento Agent de PreToolUse/PostToolUse) em JSONL por sessão, com varredura de arquivos órfãos acima de 24h no SessionStart. — `scripts/agents-hook.sh` · `state_file`
✓ Extrai métricas do tool_response (tokens, iterações, contagem de tool use, status) para somar na linha 3 da statusline. — `scripts/agents-hook.sh` · `metrics`
✓ Instalador que injeta statusLine, hooks marcados com crystools:true e a variável de modo de ícones no settings.json do Claude Code via jq, preservando o resto. — `scripts/install.sh` · `CRYSTOOLS_SL_ICONS`
✓ Desinstalador que remove statusLine, env e hooks marcados do settings.json sem tocar nas entradas de terceiros. — `scripts/uninstall.sh` · `SETTINGS`

### dammyjay93/interface-design — descartar

- Código: 15 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Nenhum arquivo de código encontrado; linguagens por bytes: nenhuma — `README.md` · `-`
✓ Skill de design contém só SKILL.md em Markdown, sem lógica — `.claude/skills/interface-design/SKILL.md` · `-`
✓ Comandos do Claude são prompts em .md (design-review, design-deslop) — `.claude/commands/design-review.md` · `-`
✓ Manifestos de plugin/marketplace, não código — `.claude-plugin/plugin.json` · `-`
✓ Config de agente externo em YAML declarativo — `.claude/skills/interface-design/agents/openai.yaml` · `-`
✓ Templates de texto de sistema (precision/warmth), sem mecanismo — `reference/system-template.md` · `-`
✗ Config de deploy Vercel — `website/.vercel/project.json` · `-`

### dan1d/statusline — descartar

- Código: 16 arquivos, 19 KB; linguagens: js 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (cobertura implícita de status/barra em F19.4, F23 e 37.22)

✓ Lê JSON da sessão do Claude Code pelo stdin e renderiza uma linha de status com tema — `lib/statusline.js` · `main`
✓ Detecta raiz do repositório e informações de git (branch, dirty, diff numstat) via execSync — `lib/project.js` · `getGitDiffStats`
✓ Carrega e salva configuração em ~/.claude/statusline-config.json — `lib/config.js` · `load`
✓ Hook de SessionStart que garante a existência do arquivo de configuração — `lib/ensure-config.js` · `config`
✓ Sistema de temas plugáveis (compact, full, minimal, powerline) que recebem dados e retornam string com cores ANSI — `themes/powerline.js` · `render`
✓ Conta todos do transcript buscando pela string "type":"todo" — `lib/statusline.js` · `countTodos`
✗ Instalado como plugin do Claude Code com hooks declarados — `hooks/hooks.json` · `plugin.json`

### deftio/quikchat — descartar

- Código: 134 arquivos, 48 KB; linguagens: js 7 arq., cjs 4 arq., sh 2 arq.; licença detectada: LICENSE.txt: quikchat is Copyright (c) 2023-, M. A. Chatterjee <manu at deftio dot com> All rights reserved. (modelo: BSD-2-Clause (site/site-chrome.js e LICENSE.txt indicam copyright deftio; o rodapé do site declara BSD-2-Clause))
- Serve ao zylos: Nada no núcleo: é UI de chat em JS puro para navegador, enquanto o cockpit do zylos é Leptos/WASM Rust (F23) e o desktop é Tauri (F19). No máximo serve como referência visual para renderização de markdown/código no cockpit, mas o plano já cobre isso em F23.
- Já no plano: não

✓ Widget de chat que injeta DOM no navegador com área de título, mensagens e entrada, com listeners de teclado e ResizeObserver — `src/quikchat.js` · `_createWidget`
✓ Renderização de blocos de fence com bibliotecas carregadas de CDN (highlight.js, MathJax, Mermaid, Leaflet, DOMPurify) — `src/quikchat-md-full.js` · `postProcessMessage`
✓ Subclasse que pré-configura quikdown como formatador de mensagens markdown — `src/quikchat-md.js` · `quikchatMD`
✓ Sanitização opcional de conteúdo via escapeHTML ou função customizada antes de formatar — `src/quikchat.js` · `_processContent`
✓ Histórico de mensagens rastreado em memória com tags de grupo e visibilidade por mensagem — `src/quikchat.js` · `messageAddFull`
✓ Verificador de CSS que detecta propriedades estruturais dentro de blocos de tema — `dev/check-css.cjs` · `themeRegex`
✓ Build multi-formato (UMD/CJS/ESM) com Rollup para três entradas (quikchat, quikchat-md, quikchat-md-full) — `rollup.config.js` · `basePlugins`

### deftio/quikdown — descartar

- Código: 543 arquivos, 151 KB; linguagens: js 81 arq., cjs 16 arq., sh 4 arq.; licença detectada: BSD (modelo: BSD)
- Serve ao zylos: nada — é uma biblioteca JS de renderização Markdown para navegador; o cockpit Leptos do zylos precisa de um parser em Rust, e a funcionalidade equivalente (renderização de Markdown no chat) já é domínio da F23. O único ponto tangencial, o servidor MCP de docs, está coberto pela F27A.
- Já no plano: não

✓ Parser Markdown baseado em scanner de linha com escapação de HTML para prevenir XSS e placeholders para blocos de código — `src/quikdown.js` · `quikdown`
✓ Conversor Markdown para AST tolerante a erros, com limite de iteração contra laço infinito — `src/quikdown_ast.js` · `quikdown_ast`
✓ Conversor bidirecional HTML→Markdown que percorre o DOM e reconstrói a marcação a partir de atributos data-qd — `src/quikdown_bd.js` · `quikdown_bd.toMarkdown`
✓ Renderizador de AST (ou Markdown/JSON/YAML) para HTML com sanitização de URL — `src/quikdown_ast_html.js` · `quikdown_ast_html`
✓ Sanitização de URLs em atributos como href/src/action/xlink:href — `src/quikdown.js` · `sanitizeUrl`
✓ Loader preguiçoso de basemap TopoJSON offline para um editor standalone com Leaflet e MathJax — `src/basemap_loader.js` · `loadOfflineBasemap`
✓ Existe um binário MCP para hospedar documentação (exemplos de doc-host em examples/mcp-doc-host/), mas é JavaScript e focado em servir docs — `bin/quikdown-mcp` · `quikdown-mcp`

### derjochenmeyer/claude-code-craft-statusline — descartar

- Código: 23 arquivos, 18 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: o zylos já tem barra de status planejada no item 37.22 (acabamento de interface). No máximo, o esquema de semáforo de contexto (degradação por tokens absolutos antes do alerta percentual) é uma heurística interessante, mas o cockpit Leptos não reaproveitaria código bash.
- Já no plano: 37.22 (barra de status/acabamento de interface); heurística de alerta de contexto tangencia 37.6 (/contexto e /compactar)

✓ Renderiza barra de status via statusLine.command do settings.json do Claude Code, lendo JSON do stdin com jq — `scripts/craft-statusline.sh` · `find_jq`
✓ Exibe contexto com semáforo: amarelo acima de CONTEXT_DEGRADE_AT_TOKENS (400k) e vermelho acima de CONTEXT_ALERT_AT (85%) — `scripts/craft-statusline.sh` · `CONTEXT_DEGRADE_AT_TOKENS`
✓ Mostra estado do git (staged, unstaged, untracked, conflitos, ahead/behind, stash) com paleta de cores escolhida pelo sinal dominante — `scripts/craft-statusline.sh` · `color_for_pct`
✓ Sanitiza strings influenciadas por usuário com whitelist regex e limites de comprimento antes de printf %b — `scripts/craft-statusline.sh` · `MAX_MODEL_LEN`
✓ Tem flag --doctor que relata ambiente (bash, jq, git, settings.json, caminho do renderer) — `scripts/craft-statusline.sh` · `--doctor`
✓ Descobre o transcript da sessão preferindo transcript_path do stdin, com fallback ao jsonl mais recente em ~/.claude/projects — `scripts/craft-statusline.sh` · `session_file`
✓ Configuração por variáveis CLAUDE_PLUGIN_OPTION_* com coerção booleana e defaults — `scripts/craft-statusline.sh` · `bool_opt`
✗ Testes em bats/bash para renderer e campos customizados, com CI de shellcheck — `tests/renderer.bats` · `helpers.bash não é símbolo; os testes exercitam o renderer`

### desmos-labs/desmos — descartar

- Código: 1044 arquivos, 58 KB; linguagens: go 503 arq., sh 14 arq., py 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Monta uma aplicação blockchain Cosmos com keepers de IBC, WASM e módulos próprios de rede social — `app/app.go` · `DesmosApp`
✓ Registra módulos customizados (posts, perfis, reações, relacionamentos, subspaces, tokenfactory) na configuração de depinject — `app/app_module_config.go` · `AppConfig`
✓ Constrói o AnteHandler da cadeia com decoradores do SDK, IBC e CosmWasm — `app/ante.go` · `NewAnteHandler`
✓ Exporta o estado da cadeia e validadores para gênese — `app/export.go` · `ExportAppStateAndValidators`
✓ Ponto de entrada do nó é um CLI de servidor Cosmos padrão — `app/desmos/main.go` · `NewRootCmd`
✓ Gera estado de gênese padrão a partir dos módulos básicos — `app/genesis.go` · `NewDefaultGenesisState`
✓ Configura opções do CosmWasm (plugins de query e encoders de mensagem próprios) — `app/app_config.go` · `GetWasmOpts`

### djc/tokio-retry — descartar

- Código: 11 arquivos, 16 KB; linguagens: rs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada como código a assimilar: retry/backoff para chamadas a provedores e ferramentas HTTP já é Commodities resolvido com crate pronto. No máximo usar tokio-retry como dependência pontual no gateway/provedores.
- Já no plano: não

✓ Fornece retry assíncrono genérico via trait Action e futures Retry/RetryIf com condição de retry — `src/lib.rs` · `RetryIf`
✓ Implementa backoff exponencial iterador com fator multiplicativo e teto de delay — `src/strategy.rs` · `ExponentialBackoff`
✓ Inclui estratégia de backoff fibonacci com saturação em u64::MAX — `src/strategy.rs` · `FibonacciBackoff`
✓ Inclui intervalo fixo como estratégia de retry — `src/strategy.rs` · `FixedInterval`
✓ Oferece jitter opcional atrás da feature rand — `src/strategy.rs` · `jitter`
✓ É no_std com pin_project_lite, sem lógica de aplicação, apenas mecânica de tentativas — `src/lib.rs` · `Action`
✓ Tem teste de unidade cobrindo saturação e max_delay das estratégias — `src/strategy.rs` · `exp_saturates_at_maximum_value`

### dtolnay/anyhow — descartar

- Código: 54 arquivos, 125 KB; linguagens: rs 13 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (LICENSE-APACHE e LICENSE-MIT na árvore; sem arquivo LICENSE único))
- Serve ao zylos: nada — no máximo usar como dependência normal de Cargo.toml (manipulação de erros), nada a assimilar de código ou mecanismo para os domínios do zylos.
- Já no plano: não

✓ Define um tipo Error com representação de um ponteiro único (narrow pointer) via Own<ErrorImpl> com vtable manual para apagar o tipo concreto do erro — `src/lib.rs` · `Error`
✓ Implementa a trait Context para Result e Option, adicionando contexto com backtrace capturado se ausente — `src/context.rs` · `ContextError`
✓ Iterador sobre a cadeia de causas via Error::source(), com estado Linked/Buffered para percurso em ambas direções — `src/chain.rs` · `ChainState`
✓ Construtores internos do erro montam uma ErrorVTable com funções object_drop/object_ref/object_downcast por tipo concreto — `src/error.rs` · `ErrorVTable`
✓ Resolução de especialização simulada por autoref (traits AdhocKind/TraitKind) para o macro anyhow! decidir entre mensagem ad-hoc e erro padrão — `src/kind.rs` · `AdhocKind`
✓ Formatação de 'Caused by:' com indentação numerada da cadeia de causas e impressão de backtrace capturado — `src/fmt.rs` · `Indented`
✓ Macro ensure! com parser de tokens que renderiza comparações falhas (lhs vs rhs) num buffer de 40 bytes sem alocação antes de cair para String — `src/ensure.rs` · `Buf`
✓ Suporte a no_std: sem a feature std, o backtrace é vazio e um StdError substituto só com Debug+Display é definido — `src/backtrace.rs` · `backtrace_if_absent`

### dtolnay/itoa — descartar

- Código: 16 arquivos, 20 KB; linguagens: rs 4 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença LICENSE-APACHE / LICENSE-MIT (sem arquivo único de licença na raiz))
- Serve ao zylos: Apenas como dependência opcional para acelerar serialização de inteiros (ex.: relatórios, métricas de token); não atende a nenhum requisito do plano.
- Já no plano: não

✓ Converte primitivos inteiros em strings decimais rapidamente, evitando o custo de core::fmt::Formatter, com buffer na stack — `src/lib.rs` · `Buffer`
✓ Tabela de consulta com todos os pares de dois dígitos 00..99 usada para formatar em blocos — `src/lib.rs` · `DECIMAL_PAIRS`
✓ Divisão por 100 sem instrução de divisão, via multiplicação com deslocamento — `src/lib.rs` · `divmod100`
✓ Implementação de formatação para todos os tipos inteiros via macro — `src/lib.rs` · `impl_Integer`
✓ Multiplicação de u128 retornando os 128 bits superiores, usada na otimização da formatação de u128 — `src/u128_ext.rs` · `mulhi`
✓ Benchmarks comparando itoa contra std::fmt para vários tamanhos de inteiro — `benches/bench.rs` · `do_bench`
✓ Alvo de fuzzing que valida round-trip de todos os tipos inteiros — `fuzz/fuzz_targets/fuzz_itoa.rs` · `IntegerInput`
✓ Obedece a restrições no_std e tem feature no-panic — `src/lib.rs` · `Integer`

### dtolnay/paste — descartar

- Código: 47 arquivos, 31 KB; linguagens: rs 5 arq.; licença detectada: sem arquivo de licença (modelo: Dupla MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE na árvore; ausência de arquivo LICENSE único é só convenção do autor))
- Serve ao zylos: Nada diretamente: é uma dependência auxiliar de geração de código, não um mecanismo de agentes. No máximo seria um dev-dependency para reduzir boilerplate em macros internas, o que o plano não pede.
- Já no plano: não

✓ Expõe a macro procedimental paste! que expande identificadores dentro de [<...>] e devolve o input inalterado se não houver colagem — `src/lib.rs` · `paste`
✓ Detecção da operação de colagem verificando se o grupo entre colchetes começa com '<' e termina com '>' sem tokens sobrando — `src/lib.rs` · `is_paste_operation`
✓ Converte atributos name-value como #[doc = ...] colando segmentos stringlike em um literal único — `src/attr.rs` · `do_paste_name_value_attr`
✓ Suporta modificadores de caixa lower, upper, snake e camel aplicados sobre o último segmento avaliado — `src/segment.rs` · `paste`
✓ Resolve env!(VAR) dentro da colagem, lendo variável de ambiente em tempo de compilação e substituindo '-' por '_' — `src/segment.rs` · `Segment::Env`
✓ Erros são emitidos como compile_error! com spans preservados do início ao fim — `src/error.rs` · `to_compile_error`
✓ build.rs detecta a versão do rustc e ativa cfg no_literal_fromstr para suportar compiladores antigos (1.31+) — `build.rs` · `rustc_version`

### dtolnay/quote — descartar

- Código: 37 arquivos, 84 KB; linguagens: rs 11 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OU Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE na raiz; sem LICENSE unificado))
- Serve ao zylos: nada
- Já no plano: não

✓ Macro quote! que interpola variáveis #var e repetições #(...)* para gerar proc_macro2::TokenStream — `src/lib.rs` · `quote!`
✓ Runtime interno com funções de montagem de tokens, incluindo respan de árvores de tokens para um Span dado — `src/runtime.rs` · `respan_token_tree`
✓ Trait sealed de extensão de TokenStream com append, append_all, append_separated e append_terminated — `src/ext.rs` · `TokenStreamExt`
✓ Trait de formatação especializada para construir Ident, removendo prefixo r# de identificadores raw — `src/ident_fragment.rs` · `IdentFragment`
✓ Macro format_ident! para construir identificadores com formatação e span herdado — `src/format.rs` · `format_ident`
✓ Trait Spanned interno (não API pública, usado via syn) que junta spans do primeiro ao último token — `src/spanned.rs` · `join_spans`
✓ Verificação em tempo de compilação de que repetições contêm iterador, com diagnóstico on_unimplemented — `src/runtime.rs` · `CheckHasIterator`
✓ Benchmarks comparando geração de tokens via macro versus geração não-macro do mesmo código serde — `benches/main.rs` · `run_quote_benchmark`

### dtolnay/rustversion — descartar

- Código: 36 arquivos, 25 KB; linguagens: rs 13 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença MIT e Apache-2.0 (LICENSE-APACHE e LICENSE-MIT; sem arquivo LICENSE único))
- Serve ao zylos: nada
- Já no plano: não

✓ Expõe macros attribute (stable, since, before, attr etc.) que delegam para expand::cfg, removendo o item se a condição avaliar falsa — `src/lib.rs` · `expand::cfg`
✓ Compara versão do rustc com limites de release estável (1.x) ou de nightly por data — `src/bound.rs` · `Bound`
✓ Constrói cfg_attr sintético com tokens proc_macro para incluir atributos condicionalmente — `src/expand.rs` · `try_attr`
✓ Insere o qualificador `const` em fn items respeitando qualifiers async/unsafe/extern — `src/constfn.rs` · `insert_const`
✓ Emite compile_error! com spans corretos para erros de parse da macro — `src/error.rs` · `into_compile_error`
✓ Const RUSTVERSION gerada no build script via include! de version.expr do OUT_DIR — `src/lib.rs` · `RUSTVERSION`
✗ Implementa um avaliador de expressões booleanas de seleção (Stable, Since, Before, Not, Any, All) contra a versão do compilador — `src/expr.rs` · `Expr::eval`

### dtolnay/ryu — descartar

- Código: 41 arquivos, 71 KB; linguagens: rs 20 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 ou Boost (dual license, arquivos LICENSE-APACHE e LICENSE-BOOST; sem campo license no resumo))
- Serve ao zylos: nada
- Já no plano: não

✓ Formata f64 e f32 em buffer de 24 bytes sem alocação, expondo API segura e função raw unsafe — `src/buffer/mod.rs` · `Buffer`
✓ Implementa o núcleo do algoritmo Ryū que converte bits IEEE 754 em decimal mais curto com arredondamento round-even — `src/d2s.rs` · `d2d`
✓ Escreve mantissa, ponto decimal e expoente diretamente no buffer de bytes de destino — `src/pretty/mod.rs` · `format64`
✓ Usa aritmética 128-bit e tabelas pré-computadas de potências de 5 para os caminhos comum e raro do arredondamento — `src/d2s_intrinsics.rs` · `mul_shift_all_64`
✓ Oferece feature 'small' com tabelas compactas de potências de 5 calculadas em tempo de execução — `src/d2s_small_table.rs` · `compute_pow5`
✓ Funções auxiliares de logaritmo aproximado por multiplicação e deslocamento para determinar expoentes decimais — `src/common.rs` · `log10_pow2`
✗ Crate no_std com testes exaustivos e alvo de fuzzing dedicado — `fuzz/fuzz_targets/fuzz_ryu.rs` · `fuzz_ryu`

### dtolnay/serde-repr — descartar

- Código: 23 arquivos, 9 KB; linguagens: rs 2 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE na árvore; o resumo indica 'sem arquivo de licença', mas os caminhos existem))
- Serve ao zylos: Nada diretamente: o zylos serializa structs complexas de execuções, aprovações e ferramentas, não enums C-like por discriminante numérico. Se algum dia um enum de código de status precisar ir como inteiro ao JSON, a dependência seria um crate pronto, não código a garimpar.
- Já no plano: não

✓ Gera Serialize que delega ao repr numérico do enum via match de variantes — `src/lib.rs` · `derive_serialize`
✓ Gera Deserialize que converte o número de volta para a variante usando constantes discriminantes — `src/lib.rs` · `derive_deserialize`
✓ Suporta variante padrão via atributo serde(other) — `src/parse.rs` · `parse_serde_attr`
✓ Valida que o input é enum com variantes unit e repr inteiro reconhecido (u8..isize) — `src/parse.rs` · `Input::parse`
✓ Rejeita enums genéricos e variantes não-unit com erros de compilação — `src/parse.rs` · `Input`
✗ Tem suíte de testes de erro de compilação (compiletest) cobrindo casos como enum vazio e repr ausente — `tests/compiletest.rs` · `compiletest`

### dtolnay/zmij — descartar

- Código: 20 arquivos, 72 KB; linguagens: rs 7 arq.; licença detectada: sem arquivo de licença (modelo: MIT (LICENSE-MIT presente; sem arquivo LICENSE único))
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca no_std de conversão double→string baseada em Schubfach e yy, com API Buffer::format/format_finite — `src/lib.rs` · `Buffer`
✓ Implementa multiplicação 128-bit e divisão por 10 via truques de multiplicação de alta metade — `src/lib.rs` · `umul128_hi64`
✓ Usa SIMD (SSE2/SSE4.1 em x86_64 e NEON em aarch64) para escrever dígitos e expoentes — `src/lib.rs` · `write_exp_float_simd`
✓ Define traits genéricos para f32/f64 e inteiros sem sinal que parametrizam o algoritmo — `src/traits.rs` · `Float`
✓ CÁlculo de expoente decimal sem desvio, com constantes log10 fixas — `src/lib.rs` · `compute_dec_exp`
✓ Fuzz target que garante ida-e-volta (parse(format(x)) == x) e tamanho de saída dentro do buffer — `fuzz/fuzz_targets/fuzz_zmij.rs` · `fuzz_target`
✓ Teste de tamanho das tabelas estáticas (pow10_significands etc.) para segurar o binário em 16.8K — `src/tests.rs` · `Pow10SignificandTable`
✓ Build script que detecta versão do rustc e nível de otimização para cfgs condicionais — `build.rs` · `rustc_minor_version`

### duartp/gloock — descartar

- Código: 43 arquivos, 5 KB; linguagens: py 2 arq.; licença detectada: sem arquivo de licença (modelo: OFL.txt (SIL Open Font License) para a fonte; sem arquivo de licença para o código)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório de uma fonte display: único arquivo de fonte compilada Gloock-Regular nos formatos OTF e TTF, sem qualquer código de aplicação — `fonts/otf/Gloock-Regular.otf` · `Gloock-Regular`
✓ Script Python de inicialização que reescreve URLs do README e do OFL apontando do template googlefonts para o repositório do usuário, e fixa dependências com pip freeze — `scripts/first-run.py` · `first-run`
✓ Pipeline de build da fonte via GitHub Actions herdado do template googlefonts-project-template — `.github/workflows/build.yaml` · `build`
✓ Fonte editável no formato Glyphs com variantes de design (designspace) e arquivos UFO (plist, features.fea) como código-fonte da tipografia — `sources/Gloock.glyphs` · `Gloock`
✓ Licença de fonte aberta OFL apenas para a tipografia; não há licença de software aplicável ao código do repositório — `OFL.txt` · `OFL`
✓ Configuração de fontmake/fontbakery da família, não contém lógica de agente, gateway, RAG ou execução de código — `sources/config.yaml` · `familyName`
✗ Parser YAML improvisado por regex que extrai familyName e lista de fontes de sources/config.yaml para os builds — `scripts/read-config.py` · `read-config`

### afforai/logically — indisponível

repositório inexistente ou privado

### awaken7050dev/anti-slop-ui — indisponível

repositório inexistente ou privado

### comfyui/comfyui_diffueraser — indisponível

repositório inexistente ou privado

### cubiq/comfyui-sam2 — indisponível

repositório inexistente ou privado
