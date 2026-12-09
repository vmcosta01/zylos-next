# Catálogo — lote 046

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 3 · descartar 45 · indisponível 2 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [codika-io/clave](https://github.com/codika-io/clave) | garimpar | Código real e maduro de shell desktop Electron/servidor Effect com contract tipado e migração incremental IPC→servidor, mas é TypeScript (não Rust) e a categoria antiga de memória/RAG não bate com o que o código faz |
| 2 | [currysoftware/rust-stemmers](https://github.com/currysoftware/rust-stemmers) | garimpar | Biblioteca real e madura de stemmers Snowball em Rust puro, incluindo português, útil como componente léxico do RAG do F22, mas é um crate pronto de embutir, não um mecanismo novo a analisar a fundo. |
| 3 | [cytostack/openwolf](https://github.com/cytostack/openwolf) | garimpar | Código TS real e testado de gerenciamento de contexto/harness para agentes CLI (Claude Code, Codex, OpenCode), com mecanismos concretos que valem ideia, mas linguagem e licença (AGPL) impedem cópia direta para o Rust do zylos. |
| 4 | [brianpetro/obsidian-smart-connections](https://github.com/brianpetro/obsidian-smart-connections) | descartar | É um plugin de UI do Obsidian para exibir conexões semânticas; o motor de embeddings/RAG vive em dependências externas (smart-env/smart-collections), não neste código, e o plano já cobre memória/RAG local (F22) e memória em camadas (34.20). |
| 5 | [briansmith/ring](https://github.com/briansmith/ring) | descartar | ring é uma biblioteca criptográfica de baixo nível (AEAD, digest, ECDSA, RSA) sem qualquer relação com memória/RAG ou com o código-fonte do zylos; o código é real e de altíssima qualidade, mas não é reaproveitável como mecanismo de agente |
| 6 | [briansmith/untrusted](https://github.com/briansmith/untrusted) | descartar | Código real e de qualidade, mas é uma micro-biblioteca genérica de parsing sem pânico (Input/Reader) para protocolos tipo ASN.1/TLS; nada tem a ver com memória/RAG e, se um dia fosse preciso, viraria dependência de Cargo.toml, não código a assimilar. |
| 7 | [burntsushi/jiff](https://github.com/burntsushi/jiff) | descartar | Biblioteca de data/hora de altíssima qualidade, mas não tem nada a ver com memória/RAG (categoria antiga errada); é dependência utilitária, não mecanismo a assimilar. |
| 8 | [c2sp/wycheproof](https://github.com/c2sp/wycheproof) | descartar | É um repositório de vetores de teste criptográficos (JSON) e ferramenta CLI em Go para mantê-los; nada relacionado a memória/RAG ou agentes de IA. |
| 9 | [calesthio/sessionanchor](https://github.com/calesthio/sessionanchor) | descartar | Python puro, não Rust, com memória de sessão simples em SQLite para Claude Code; o plano zylos já cobre memória semântica, compaction e contexto em camadas de forma mais avançada (F22, 34.20, 35.8, 37.6). |
| 10 | [campfirein/byterover-cli](https://github.com/campfirein/byterover-cli) | descartar | É um CLI/TUI em TypeScript com casca de daemon e web UI; os trechos não mostram nenhum mecanismo de memória/RAG implementado (só nomes de arquivo na árvore), e a licença ELv2 impede reaproveitamento direto. |
| 11 | [carloshpdoc/memorydetective-plugin](https://github.com/carloshpdoc/memorydetective-plugin) | descartar | Repositório sem nenhum código real: apenas arquivos de documentação e configuração (README, SKILL.md, JSON), 0 bytes de código em nenhuma linguagem. |
| 12 | [catalystbyzoho/claude-plugin](https://github.com/catalystbyzoho/claude-plugin) | descartar | Não é memória/RAG: é um plugin Claude com skills em Markdown para a plataforma Zoho Catalyst e um único hook JS de bootstrap de sessão; nada reaproveitável para o zylos. |
| 13 | [cbellbell-spin/kate-career-coach](https://github.com/cbellbell-spin/kate-career-coach) | descartar | Plugin pessoal de coaching de carreira para Claude Code (JS/Python) com estado em JSON/Redis e hooks de transcript; nada de memória/RAG genérico reaproveitável ao núcleo Rust do zylos. |
| 14 | [cberner/redb](https://github.com/cberner/redb) | descartar | É um banco chave-valor embutido ACID (copy-on-write B-tree, MVCC) real e bem construído, mas o zylos já padronizou SQLite com FTS5/sqlite-vec nas fases de persistência e RAG, e nenhuma fase pede trocar o storage. |
| 15 | [chalk/chalk](https://github.com/chalk/chalk) | descartar | Biblioteca JS de cores ANSI para terminal, sem relação com memória/RAG ou qualquer mecanismo de agentes; código real, mas irrelevante ao zylos. |
| 16 | [chasedredmon/csharp-aesthetic-architecture](https://github.com/chasedredmon/csharp-aesthetic-architecture) | descartar | Não há código real: só documentação/markdown (SKILL.md e guias de arquitetura C#), sem nenhum byte de código, incompatível com o stack Rust do zylos. |
| 17 | [chenglou/pretext](https://github.com/chenglou/pretext) | descartar | Biblioteca TypeScript de layout de texto (previsão de quebras de linha compatível com motores de navegador) com harness de testes; nada de memória, RAG ou agentes de IA. |
| 18 | [chenlei1700/obsidian-sync](https://github.com/chenlei1700/obsidian-sync) | descartar | Script Python de ~14 KB que sincroniza .md/.pdf de um projeto para um vault do Obsidian via symlink/copy com manifest JSON; utilidade de nicho pessoal, sem relação com os mecanismos de memória/RAG do zylos. |
| 19 | [chintanpatel24/flint](https://github.com/chintanpatel24/flint) | descartar | App de notas em React/Electron (TypeScript) com memória heurística de palavras-chave em Python; nada de Rust nem RAG real, e tudo que faz já está coberto pelo plano do zylos. |
| 20 | [chucks-ai/claude](https://github.com/chucks-ai/claude) | descartar | Não há código real: são só arquivos de configuração de plugin e Markdown de skills (RPG), zero bytes de código, nada aproveitável ao zylos. |
| 21 | [cjgl23/claude-memory-bank-plugin](https://github.com/cjgl23/claude-memory-bank-plugin) | descartar | É um único hook bash de 3 KB que compara mtimes para lembrar de atualizar arquivos Markdown de memória; sem mecanismo reaproveitável para o zylos. |
| 22 | [clankercode/claude-inject-idle-time](https://github.com/clankercode/claude-inject-idle-time) | descartar | Plugin JavaScript para hooks do Claude Code que injeta marcações de tempo ocioso no prompt; pequeno, fora do escopo Rust/memória-RAG do zylos, e o que poderia valer (estado de sessão persistente com lock e gravação atômica) já é coberto pelo plano |
| 23 | [clientio/jointjs-claude-playground](https://github.com/clientio/jointjs-claude-playground) | descartar | Não há nenhum código real: 13 arquivos, zero bytes de código, só Markdown de skills/templates e um JSON de plugin, sem licença. |
| 24 | [codecov/codecov-action](https://github.com/codecov/codecov-action) | descartar | É um wrapper de GitHub Action para upload de cobertura de testes; o código real é uma calculadora de demo e um gerador de changelog, nada relevante a memória/RAG do zylos. |
| 25 | [codyhxyz/first-principles-review](https://github.com/codyhxyz/first-principles-review) | descartar | Não há código real: é só um plugin/skill de prompt (SKILL.md) para revisão de código, sem mecanismo reaproveitável para o zylos. |
| 26 | [context-link/context-link-plugin](https://github.com/context-link/context-link-plugin) | descartar | Não há nenhum código real: 10 arquivos, 0 bytes de código, só Markdown e JSON de metadados (comandos e skills em prompt para Claude) |
| 27 | [context-link/email-triage-plugin](https://github.com/context-link/email-triage-plugin) | descartar | Repositório só com Markdown, JSONs de plugin e capturas de tela: nenhum código real, 24 arquivos sem bytes de código e sem licença. |
| 28 | [cosmos/ibc-go](https://github.com/cosmos/ibc-go) | descartar | Protocolo IBC entre blockchains em Go (Cosmos SDK), sem qualquer relação com memória/RAG ou com o zylos; os trechos mostram roteamento de módulos IBC, não mecanismos de agentes. |
| 29 | [craigsdennis/vanilla-chat-workers-ai](https://github.com/craigsdennis/vanilla-chat-workers-ai) | descartar | Demo didática de chat SSE no Cloudflare Workers AI (Hono + JS no cliente), sem memória/RAG, sem persistência e sem nada reaproveitável para o Rust do zylos. |
| 30 | [crossbeam-rs/crossbeam](https://github.com/crossbeam-rs/crossbeam) | descartar | Biblioteca de primitivas de concorrência (canais, filas, epoch GC), nada a ver com memória/RAG de agentes nem com mecanismo não coberto pelo plano; é dependência de infra, não código a garimpar. |
| 31 | [crypto-org-chain/chain-main](https://github.com/crypto-org-chain/chain-main) | descartar | Blockchain Cosmos SDK em Go (chain-maind), sem qualquer relação com memória/RAG ou agentes de IA; nenhum mecanismo aproveitável pelo zylos. |
| 32 | [crytic/echidna](https://github.com/crytic/echidna) | descartar | Fuzzer de contratos Solidity escrito em Haskell (nada de Rust, nada de memória/RAG); os trechos de código reais disponíveis são só scripts de build/CI, e o que existe de agente/MCP é específico do domínio Ethereum. |
| 33 | [curl/curl-fuzzer](https://github.com/curl/curl-fuzzer) | descartar | Fuzzer de protocolos em C++/Python para o curl, sem qualquer relação com memória/RAG ou agentes de IA; nada reaproveitável ao projeto Rust do zylos. |
| 34 | [cyberboysumanjay/inshorts-news-api](https://github.com/cyberboysumanjay/inshorts-news-api) | descartar | Scraper Flask de 3 arquivos Python que apenas consome a API interna do site inshorts e formata JSON de notícias; zero relação com agentes, memória ou RAG do zylos. |
| 35 | [cyclebottom/risk-skill](https://github.com/cyclebottom/risk-skill) | descartar | Não há código algum: só arquivos de manifesto do marketplace de plugins do Claude e um SKILL.md em Markdown, sem linguagem de programação e sem licença. |
| 36 | [cyrealtype/lora-cyrillic](https://github.com/cyrealtype/lora-cyrillic) | descartar | Repositório de uma fonte tipográfica (Lora com suporte a cirílico) construída com o template do Google Fonts; não há código de memória/RAG nem nada relacionado a agentes de IA. |
| 37 | [daac-tools/daachorse](https://github.com/daac-tools/daachorse) | descartar | Biblioteca genérica de automato de Aho-Corasick (double-array) para casamento de múltiplos padrões; não é sistema de memória/RAG nem tem mecanismo que o plano do zylos já não cubra de outra forma. |
| 38 | [danielagallardoio/blueprint-trigger](https://github.com/danielagallardoio/blueprint-trigger) | descartar | Repositório sem nenhum código real: apenas manifestos de plugin Claude e um SKILL.md em Markdown, com 0 bytes de código em qualquer linguagem. |
| 39 | [danni-ke/memoorb](https://github.com/danni-ke/memoorb) | descartar | App Python/Gradio de chat com livros via LangChain+Chroma; é um tutorial de RAG genérico, sem mecanismo reaproveitável em Rust que o plano já não cubra melhor. |
| 40 | [dao-ailab/flash-attention](https://github.com/dao-ailab/flash-attention) | descartar | Biblioteca CUDA/C++ de kernels de atenção rápida para treino/inferência de transformers em GPU — nada ligado a memória/RAG nem a agentes; o zylos não compila nem executa kernels CUDA. |
| 41 | [davea42/libdwarf-code](https://github.com/davea42/libdwarf-code) | descartar | É uma biblioteca C madura de leitura/escrita de DWARF (informação de depuração de binários), sem qualquer relação com memória/RAG ou agentes de IA; nada do código serve ao zylos. |
| 42 | [david-mazig/project-pilot](https://github.com/david-mazig/project-pilot) | descartar | Coleção de hooks/scripts JavaScript para o Claude Code (ledger de mudanças, snapshot/restore de .pilot, síntese de sessão); nada de memória/RAG em Rust e tudo coberto por itens já planejados. |
| 43 | [daxgoon/tula](https://github.com/daxgoon/tula) | descartar | Coleção de scripts bash de lint/score de qualidade de código (skill Claude Code), sem Rust, sem memória/RAG nem mecanismo reaproveitável ao zylos. |
| 44 | [dev-gyus/claude-code-sync](https://github.com/dev-gyus/claude-code-sync) | descartar | É uma CLI TypeScript de backup/sync de dotfiles do Claude Code via Git (cópia de arquivos + git push/pull); nada de memória/RAG real e os mecanismos (scanner de dados sensíveis, sync multi-máquina) já estão cobertos pelo plano |
| 45 | [django/django](https://github.com/django/django) | descartar | Framework web em Python sem qualquer relação com memória/RAG ou agentes de IA; nada do código é reaproveitável no zylos. |
| 46 | [dmlc/dlpack](https://github.com/dmlc/dlpack) | descartar | DLPack é um cabeçalho C/C++ de interoperabilidade de tensores (ABI de GPU/tensor entre frameworks de ML), sem qualquer relação com memória/RAG ou com agentes de IA do zylos. |
| 47 | [dockur/windows](https://github.com/dockur/windows) | descartar | Código real e bem construído, mas é um orquestrador shell de VMs Windows no Docker (QEMU/KVM); não tem nada de memória, RAG ou embeddings, categoria original totalmente errada. |
| 48 | [docpler/docpler-python](https://github.com/docpler/docpler-python) | descartar | Projeto Python minúsculo (3 arquivos, ~2 KB) só para converter HWP→Markdown como plugin do markitdown, sem nenhum mecanismo de memória/RAG; o wrapper real (hwp_to_markdown) nem está no repositório. |
| 49 | [brettdavies/brett-gbrain-skillpack](https://github.com/brettdavies/brett-gbrain-skillpack) | indisponível | repositório inexistente ou privado |
| 50 | [codeabra/iai-personal-memory-engi](https://github.com/codeabra/iai-personal-memory-engi) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### codika-io/clave — garimpar

- Código: 2898 arquivos, 223 KB; linguagens: ts 991 arq., tsx 237 arq., mjs 46 arq., sh 6 arq., cjs 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco diretamente (é TS/Electron, o zylos usa Rust/Leptos/Tauri), mas os padrões são referências fortes: o roteador de migração incremental IPC→servidor cabe no F18 (gateway servindo o cockpit), o ledger de escrita idempotente no 32.4, e o host com pedidos de permissão explicados no laço do agente (F14/F15). O canal autenticado para celular é paralelo ao 32.12/F29.
- Já no plano: F18 (18.5), F14 (14.1, 14.5), F15, 32.4, F29/32.12

✓ Roteador de métodos que move chamadas do preload do IPC para o servidor uma a uma, com endpoint resolvido por chamada e sem fallback silencioso — `packages/client/src/router.ts` · `createMethodRouter`
✓ Canal WebSocket para clientes externos (celular) com autenticação obrigatória por API key em comparação constante, bind em loopback, allowlist de Origin e teto de payload de 1 MB — `packages/clave-channel/src/server.ts` · `ClaveChannelServer`
✓ Servidor embutido composto por domínios (sessões, arquivos de workspace, git, rotinas, dispositivos móveis, artefatos) sobre camadas de Effect com event store e push hub — `packages/server/src/runtime.ts` · `ServicesLive`
✓ Ledger de escrita do lado do servidor para idempotência de mensagens escritas pela onda mobile — `packages/server/src/index.ts` · `WriteLedger`
✓ Host de sessão decorado que transforma pedidos de permissão de ferramenta em perguntas nativas no chat e explica cada permissão em linguagem simples — `src/main/index.ts` · `requestAwareSessionHost`
✓ Contrato de fio compartilhado entre servidor e clientes, um namespace por domínio com versão do contrato — `packages/contract/src/index.ts` · `CONTRACT_VERSION`
✓ Shell Electron com teardown em escada entre janelas, servidor in-process/anexo/separado decidido no boot e segredos fora do environment do processo — `src/main/index.ts` · `bootServer`

### currysoftware/rust-stemmers — garimpar

- Código: 76 arquivos, 126 KB; linguagens: rs 24 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Poderia ser dependência do zylos-rag no F22 para radicalização lexical em português (e outras línguas) na busca BM25/FTS5 do item 22.3, melhorando a busca híbrida ao reduzir palavras ao radical. Uso direto como crate, sem adaptação relevante.
- Já no plano: F22 (22.2, 22.3) cobre busca híbrida BM25+vetor, mas não menciona stemming; stemmer seria um refinamento dentro do 22.3

✓ Expõe uma enum com 19 idiomas e um Stemmer criado por algoritmo, incluindo Algorithm::Portuguese — `src/lib.rs` · `Algorithm`
✓ Interface pública reduz-se a criar o stemmer e chamar stem, que devolve Cow<str> da palavra radicalizada — `src/lib.rs` · `Stemmer::create`
✓ Implementa o runtime Snowball em Rust com cursor, bra/ket, grupos de caracteres por bitfield e busca binária entre sufixos (among) — `src/snowball/snowball_env.rs` · `SnowballEnv`
✓ Registro de sufixo usado pelos algoritmos gerados, com chave, resultado e callback opcional genérico — `src/snowball/among.rs` · `Among`
✓ Stemmer português gerado pelo compilador Snowball presente como módulo de algoritmo — `src/snowball/algorithms/portuguese.rs` · `stem`
✓ Testes de cada idioma comparam vocabulário e resultado esperado em arquivos de dados reais (voc_pt.txt/res_pt.txt) — `src/lib.rs` · `portuguese_test`
✓ Vem com dados de teste Snowball oficiais de 14 idiomas e os arquivos .sbl na árvore — `test_data/res_pt.txt` · `stem`
✓ Código não aleatório: todos os arquivos de algoritmo são gerados pelo compilador Snowball e usam o mesmo runtime — `src/snowball/algorithms/mod.rs` · `pub mod portuguese`

### cytostack/openwolf — garimpar

- Código: 301 arquivos, 42 KB; linguagens: ts 150 arq., tsx 22 arq., mjs 5 arq., py 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Serve como referência de ideias, não de código: o mapa de contexto com PageRank sobre índice de símbolos, o ledger de tokens medido das transcrições (contra o 37.7) e o governador de saída de Bash podem inspirar itens novos nas F34/F37. O esquema de hooks do Codex/OpenCode é referência para os 27.9/27.10. A memória aprovada por revisão humana dialoga com 34.20 e 32.6.
- Já no plano: parcial: F22, 34.20, 35.8, 37.3, 37.7, 27.9-27.10

✓ Injeta hooks no Codex registrando comandos node em .codex/hooks.json, fazendo merge preservando hooks do usuário e sem corromper config.toml — `src/agents/codex.ts` · `buildCodexHooks`
✓ Registro de adaptadores de agentes externos (codex, gemini, cursor, antigravity) com detecção automática do que está instalado — `src/agents/index.ts` · `detectInstalledAgents`
✓ Plugin OpenCode com envelho de eventos session/step/tool, dedupe de fim de turno e reconciliação idempotente de uso por id de evento — `src/templates/opencode-plugin/core.ts` · `handleOpenCodeEvent`
✓ CLI com comando map que produz visão token-orçada dos arquivos mais importantes via PageRank personalizado sobre índice de anatomia — `src/cli/index.ts` · `mapCommand`
✓ Comando bench faz benchmark A/B com/sem o sistema medido de transcrições reais do harness — `src/cli/index.ts` · `benchCommand`
✓ Ledger de tokens que compara estimado vs medido a partir de transcrições, com worker e relatórios — `src/tracker/token-ledger.ts` · `token-ledger`
✓ Memória de sessão com revisão, aprovação e revogação por administrador (snapshot aprovado de instruções duráveis) — `src/cli/memory-review.ts` · `approveMemory`
✗ Governador de saída de Bash e regras de pré/pós leitura/escrita por hook, com testes dedicados — `src/hooks/bash-output-governor.ts` · `bash-output-governor`

### brianpetro/obsidian-smart-connections — descartar

- Código: 188 arquivos, 46 KB; linguagens: js 72 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de essencial: a camada de UI Obsidian não é reutilizável no cockpit Leptos, e o único mecanismo minimamente interessante (incrementar top_k até satisfazer o limite com filtros JS) já é coberto pela busca híbrida do F22.3. O dedupe de get_results por promise é padrão trivial.
- Já no plano: F22 (22.1–22.8), 34.20, 35.8

✓ Plugin Obsidian que apenas cria ambiente, views e comandos; a lógica de IA vem do pacote externo obsidian-smart-env — `src/main.js` · `SmartConnectionsPlugin`
✓ Ranking de conexões é feita por similaridade de vetores já embutidos (candidate.vec e embeddings.top_k), sem motor próprio de embeddings — `src/items/connections_list.js` · `filter_and_score`
✓ Dedupe de chamadas a get_results com promise única e cache por WeakMap de parâmetros — `src/items/connections_list.js` · `get_results`
✓ Coleção de configurações de exibição (limite, filtros de path/frontmatter, gráfico) sem persistência de dados — `src/collections/connections_lists.js` · `ConnectionsLists`
✓ Renderização de lista/gráfico de resultados com ações de UI (refresh, expandir, copiar links) — `src/components/connections_codeblock.js` · `post_process`
✓ Filtros de resultados por fragmento de caminho e frontmatter aplicados apenas à exibição, não à indexação — `src/collections/connections_lists.js` · `parse_frontmatter_filter_lines`
✓ View de rodapé com estado dobrado salvo em localStorage — `src/components/connections_footer_view.js` · `get_footer_connections_folded`
✓ Migrações de configurações de exibição do plugin, não de dados semânticos — `migrations/migrate_hidden_connections.js` · `migrate_hidden_connections_collection`

### briansmith/ring — descartar

- Código: 457 arquivos, 48 KB; linguagens: rs 181 arq., h 19 arq., c 10 arq., sh 8 arq., py 3 arq.; licença detectada: LICENSE: *ring* uses an "ISC" license, like BoringSSL used to use, for new code files. See LICENSE-other-bits for the text of tha (modelo: ISC (estilo BoringSSL), com arquivos extras descritos em LICENSE-other-bits)
- Serve ao zylos: nada diretamente como código de agente; no máximo seria dependência passiva de criptografia (ex.: assinatura Ed25519 do item 35.4 já planejada), que o ecossistema Rust já atende via crates maduros sem precisar garimpar este repositório
- Já no plano: não (nada de RAG/memória; apenas tangencialmente relevante à cripto do 35.4, já coberta por dependências)

✓ Implementa AEAD (AES-GCM, ChaCha20-Poly1305) com chaves ligadas a sequências de nonce e abertura com zeroização do plaintext em falha de autenticação — `src/aead/mod.rs` · `open_within`
✓ Contexto de digest Init-Update-Finish multi-etapa para SHA-2/SHA-1 com detecção de saturação do contador de bits — `src/digest/mod.rs` · `Context`
✓ Detecção e cache de recursos de CPU por arquitetura (aarch64, x86_64 etc.) como witness zero-sized não-Send — `src/cpu/mod.rs` · `GetFeature`
✓ Blocos de construção de tempo constante: verificação de igualdade de slices e XOR em palavras — `src/bb/mod.rs` · `verify_slices_are_equal`
✓ Aritmética bignum com Montgomery, limbs e limites MIN/MAX_LIMBS para operações RSA/EC — `src/arithmetic/mod.rs` · `LimbSliceError`
✓ Suporte a curvas P-256/P-384/Curve25519 com tabela de Curve por ponteiros de função (geração e verificação de chave) — `src/ec/mod.rs` · `CurveID`
✓ Erros de tempo de execução frios e apagados (Unspecified) para não vazar detalhes de falha criptográfica — `src/error/mod.rs` · `Unspecified`
✓ Biblioteca no_std com feature flags documentadas, incluindo suporte a wasm32-unknown-unknown via Web APIs — `src/lib.rs` · `SecureRandom`

### briansmith/untrusted — descartar

- Código: 17 arquivos, 24 KB; linguagens: rs 4 arq., sh 2 arq.; licença detectada: LICENSE.txt: // Copyright 2015-2016 Brian Smith. // (modelo: ISC (permissiva, copyright 2015-2021 no LICENSE.txt))
- Serve ao zylos: Nada diretamente: não é memória/RAG nem qualquer área do plano. No máximo seria uma dependência opicional para parsing de respostas não confiáveis de provedores/ferramentas (tema próximo do F26.2), adquirível direto do crates.io sem garimpo de código.
- Já no plano: não

✓ Biblioteca no_std para parsing de entrada não confiável sem pânico e sem alocação, com padrão Input/Reader para parsers descendentes recursivos — `src/lib.rs` · `read_all_optional`
✓ Wrapper de &[u8] cujos métodos nunca entram em pânico e evita implementar PartialEq/Eq para não criar canal lateral de comparação — `src/input.rs` · `Input`
✓ Cursor somente leitura e somente para frente que garante que nenhum byte é processado mais de uma vez e que o fim do input é checado automaticamente — `src/reader.rs` · `Reader`
✓ Slice interno que não expõe operações que possam pânico e evita Debug/Eq para não vazar informação sobre o valor — `src/no_panic.rs` · `Slice`
✓ Leitura de bytes com checagem de overflow e erro EndOfInput em vez de pânico — `src/reader.rs` · `read_bytes`
✓ Scripts de build focados em cross-compilation (Android, ARM, musl, wasm32) e cobertura, nada relacionado a RAG ou memória — `mk/cargo.sh` · `rustflags_self_contained`

### burntsushi/jiff — descartar

- Código: 340 arquivos, 51 KB; linguagens: rs 160 arq., lua 1 arq.; licença detectada: MIT (modelo: MIT OU UNLICENSE (dual, arquivos LICENSE-MIT e UNLICENSE))
- Serve ao zylos: Nada como componente de memória/RAG. No máximo, serviria como dependência de data/hora (fusos, agendamento de `agenda.acordar_em` e cron do SOAR), algo a decidir em F20/F31, não a assimilar código.
- Já no plano: não

✓ Crate embute o banco IANA de fusos como dados TZif concatenados no binário e expõe busca binária por nome, ignorando maiúsculas — `crates/jiff-tzdb/lib.rs` · `TZIF_DATA`
✓ Crate core sem_std com primitivas civis e Timestamp conversíveis para data/hora civil — `crates/jiff-core/src/lib.rs` · `Timestamp`
✓ CLI interna gera os dados do tzdb (zoneinfo, zonas do Windows, tabelas CRC32) — `crates/jiff-cli/cmd/mod.rs` · `run`
✓ Integração Diesel com wrappers de Timestamp/Date/DateTime para MySQL, PostgreSQL e SQLite — `crates/jiff-diesel/src/lib.rs` · `ToDiesel`
✓ Conversões tipadas entre Jiff e ICU4X por traits próprios — `crates/jiff-icu/src/lib.rs` · `ConvertFrom`
✓ Dependência específica por alvo que só embute o tzdb no Windows, usando a cópia do sistema no Unix — `crates/jiff-tzdb-platform/lib.rs` · `jiff_tzdb`
✗ Parser de dados TZif/ZIC do sistema com snapshots de teste por fuso (inclui America/Sao_Paulo) — `crates/jiff/src/tz/tzif.rs` · `TimeZone::tzif`

### c2sp/wycheproof — descartar

- Código: 505 arquivos, 42 KB; linguagens: go 19 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Embute os vetores de teste e os esquemas JSON num filesystem Go acessível via fs.FS para código downstream — `testvectors.go` · `TestVectors`
✓ CLI com subcomandos fmt/lint/add/update/replace/scaffold para gerenciar arquivos de vetores — `tools/vectorgen/main.go` · `handlers`
✓ Valida vetores contra JSON Schema declarado e invariantes estruturais (tcId únicos, numberOfTests correto) — `vectorgen/lint.go` · `Lint`
✓ Adiciona grupos de teste a arquivos de vetores com renumeração de tcId e escrita atômica — `vectorgen/add.go` · `Add`
✓ Formatação canônica de JSON preservando ordem de chaves e escrita atômica via temp+rename — `vectorgen/format.go` · `FormatBytes`
✓ Objeto JSON ordenado genérico que preserva ordem de membros no round-trip — `vectorgen/ordered.go` · `OrderedObject`
✓ Substitui um grupo de testes por fonte (name@version) renumerando todos os testes — `vectorgen/replace.go` · `Replace`

### calesthio/sessionanchor — descartar

- Código: 30 arquivos, 42 KB; linguagens: py 12 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: F22 (22.1-22.8), 34.20, 35.8, 37.6

✓ CLI Python com subcomandos init/boot/save/query/index/compact/stats para memória de contexto de sessão, não biblioteca Rust — `src/sessionanchor/cli.py` · `main`
✓ Briefing de sessão que junta entradas de nível L0/L1 e roda compactação automática antes de gerar o contexto (~2000 tokens) — `src/sessionanchor/boot.py` · `boot`
✓ Compactação L1 por idade (14 dias), teto de 20 entradas ativas, itens completados e sobrescritos rebaixados a L2/arquivados — `src/sessionanchor/compact.py` · `compact_l1`
✓ Índice de repositório via regex sem AST que extrai exports/funções/classes de JS/TS/Python/SQL e agrupa por módulo — `src/sessionanchor/index.py` · `build_index`
✓ Parser de .contextignore estilo gitignore com redação de segredos (AWS, OpenAI, GitHub, JWT) antes de gravar no store — `src/sessionanchor/ignore.py` · `redact_secrets`
✓ Persistência em SQLite local em .claude/memory/ com init que também injeta seção no CLAUDE.md — `src/sessionanchor/init.py` · `run_init`
✓ Registro de sessões com resumo e contagem de tokens no fim da sessão — `src/sessionanchor/save.py` · `cmd_session_end`

### campfirein/byterover-cli — descartar

- Código: 2038 arquivos, 8 KB; linguagens: ts 1168 arq., tsx 191 arq., sh 5 arq., js 3 arq., mjs 2 arq.; licença detectada: LICENSE: Elastic License 2.0 (ELv2)  (modelo: Elastic License 2.0 (ELv2) — não é licença livre de código-fonte aberto)
- Serve ao zylos: Nada de concreto: os trechos mostram só casca de CLI/TUI/web; os módulos de memória, swarm e RAG que dão nome à categoria aparecem apenas como nomes na árvore, sem código demonstrado, e estão em TypeScript enquanto o zylos é Rust.
- Já no plano: não (F22 já cobre memória semântica local e 34.20 memória em três camadas com mecanismo próprio; nada aqui seria incorporado)

✓ O CLI garante um daemon global rodando (spawn com reinício por divergência de versão) antes de abrir um REPL interativo que conecta ao daemon via cliente de transporte — `src/oclif/commands/main.ts` · `ensureDaemonRunning`
✓ O CLI resolve o projeto atual com suporte a workspace link e worktree, tolerando link quebrado para não travar o REPL — `src/oclif/commands/main.ts` · `resolveProject`
✓ Mantém uma lista fixa de 26 agentes externos suportados (Claude Code, Codex, Gemini CLI, Zed etc.) como tipos literais — `src/shared/types/agent.ts` · `AGENT_VALUES`
✓ A cockpit web é uma SPA React com rotas de projetos, mudanças, contextos, tarefas e configuração, protegida por guarda de projeto — `src/webui/router.tsx` · `createBrowserRouter`
✓ A TUI de terminal usa MemoryRouter (sem histórico de navegador) com páginas de login e rotas protegidas por guarda de autenticação — `src/tui/app/router.tsx` · `AuthGuard`
✓ A TUI exporta componentes de saída em streaming e visualização de comandos, indicando renderização progressiva de mensagens do agente — `src/tui/components/index.ts` · `StreamingMessageItem`

### carloshpdoc/memorydetective-plugin — descartar

- Código: 10 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Resumo indica bytes de código 'nenhuma' e tamanho 0 KB, confirmando ausência de implementação — `README.md` · `README.md`
✓ Sem trechos de código centrais: a seção de trechos está vazia ('nenhum arquivo de código encontrado') — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ A árvore tem 10 arquivos e nenhum arquivo de código fonte; só README, LICENSE, CHANGELOG e JSON de manifesto — `plugins/memorydetective/.claude-plugin/plugin.json` · `plugin.json`
✗ O conteúdo central é uma skill em Markdown para investigação de performance, não implementação — `plugins/memorydetective/skills/perf-investigate/SKILL.md` · `SKILL.md`
✗ Configuração MCP apenas declarativa, sem servidor ou cliente implementado — `plugins/memorydetective/.mcp.json` · `.mcp.json`

### catalystbyzoho/claude-plugin — descartar

- Código: 62 arquivos, 25 KB; linguagens: js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O hook injeta contexto do workspace (org ID, project ID, ambiente lidos de `.catalystrc`) no início da sessão e exibe aviso em produção — `hooks/catalyst-context.js` · `readJsonSafe`
✓ O hook faz checagem de pré-requisitos com timeout: versão mínima do CLI Catalyst e Node 20+, classificando problemas como blocker ou warn — `hooks/catalyst-context.js` · `runPrereqChecks`
✓ Há detecção local de stacks de runtime varrendo `catalyst-config.json`/`app-config.json` com profundidade e contagem limitadas, sem chamada de rede — `hooks/catalyst-context.js` · `scanProject`
✓ Versões de runtime são extraídas por regex dos tokens de stack declarados (node20, java17, python_3_12) — `hooks/catalyst-context.js` · `detectRequiredRuntimes`
✓ Há detecção de servidor MCP Catalyst configurado apenas lendo arquivos `.mcp.json`, sem testar conectividade real — `hooks/catalyst-context.js` · `findCatalystMcp`
✓ A checagem de autenticação do CLI usa `catalyst whoami` e trata resultado instável sem afirmar estado — `hooks/catalyst-context.js` · `parseSemver`
✗ O repositório é quase todo Markdown (62 arquivos, ~25 KB, só 1 arquivo JS): skills documentais por serviço do Catalyst (datastore, functions, stratus etc.), sem biblioteca ou mecanismo de memória/RAG — `skills/catalyst-datastore/references/datastore-basics.md` · `SKILL.md`

### cbellbell-spin/kate-career-coach — descartar

- Código: 51 arquivos, 28 KB; linguagens: py 3 arq., ts 2 arq., js 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP HTTP com dois tools (kate_init_hud, kate_update_state) que fazem deep-merge de patch em estado JSON em arquivo — `mcp-server/server.js` · `handleMCPRequest`
✓ Servidor MCP local via stdio (JSON-RPC por linhas) para os mesmos tools — `mcp-server/local-server.js` · `handleRequest`
✓ Versão serverless do estado em Upstash Redis com chave única kate:state — `api/mcp/kate-server.ts` · `saveState`
✓ Hook PreToolUse que bloqueia (exit 2) escrita em arquivos protegidos salvo aprovação detectada por regex no transcript — `hooks/scripts/protect-files.py` · `has_recent_approval`
✓ Hook SessionStart que injeta instruções de contexto só quando a pasta user/ existe — `hooks/scripts/session-start-context.py` · `main`
✓ Hook Stop que exige reescrita recente (mtime <= 10 min) de session_context.md e plan.md antes de encerrar a sessão — `hooks/scripts/verify-session-writes.py` · `is_fresh`
✗ Maioria do repositório é conteúdo: skills/commands em Markdown e templates de coaching, sem lógica de memória/RAG — `skills/kate-coach/SKILL.md` · `INSTRUCTIONS`

### cberner/redb — descartar

- Código: 148 arquivos, 75 KB; linguagens: rs 75 arq., sh 2 arq., py 1 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (LICENSE-APACHE e LICENSE-MIT na raiz; o resumo diz 'sem arquivo de licença', mas os dois arquivos existem na árvore))
- Serve ao zylos: Nada essencial: é uma alternativa de storage KV que competiria com o SQLite já adotado. No máximo serviria como dependência opcional se um dia for preciso um store embutido sem SQL, mas o plano não prevê isso.
- Já no plano: não

✓ Banco embutido chave-valor ACID com MVCC, leitores concorrentes sem bloqueio, savepoints e acesso multiprocesso — `src/lib.rs` · `Database`
✓ Transações de escrita com durabilidade configurável e estatísticas de banco — `src/transactions.rs` · `WriteTransaction`
✓ Abstração de backend de storage plugável (memória, arquivo, custom) — `crates/redb-no-std-test/src/main.rs` · `StorageBackend`
✓ Page store próprio com alocador buddy, cache LRU e savepoints serializados — `src/tree_store/page_store/mod.rs` · `TransactionalMemory`
✓ Tabelas multimap com coleção dinâmica sobre B-tree — `src/tree_store/mod.rs` · `multimap_btree_stats`
✓ Derives de Key/Value para structs, funcionando em no_std — `crates/redb-derive/src/lib.rs` · `derive_value`
✓ Backend em memória sem std, com erros de backend propagados ao Database — `crates/redb-no-std-test/src/main.rs` · `InMemoryBackend`
✓ Harness de benchmark comparando com LMDB e outras engines — `crates/redb-bench/src/lib.rs` · `BenchDatabase`

### chalk/chalk — descartar

- Código: 35 arquivos, 11 KB; linguagens: js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa estilização ANSI encadeada com detecção de nível de cor (0 a 3) e builders cacheados por propriedade — `source/index.js` · `Chalk`
✓ Converte modelos de cor rgb/hex/ansi256 para os códigos ANSI suportados pelo nível atual — `source/index.js` · `createModelConverters`
✓ Aplica estilos tratando reabertura de códigos em strings que já contêm escape e reabre cor após quebras de linha — `source/index.js` · `applyStyle`
✓ Constrói estilizadores aninhados acumulando openAll/closeAll pela cadeia de pais — `source/index.js` · `createStyler`
✓ Substituição de substring com postfix inserido após cada ocorrência, otimizada para o caminho sem correspondência — `source/utilities.js` · `stringReplaceAll`
✓ Reinsere códigos de estilo ao redor de quebras de linha CRLF/LF — `source/utilities.js` · `stringEncaseCRLFWithFirstIndex`
✓ Vendoriza detecção de suporte a cor, inclusive variante para navegador — `source/vendor/supports-color/index.js` · `supportsColor`
✓ Benchmark de estilos encadeados e cacheados usando node:bench — `benchmark.js` · `benchmark`

### chasedredmon/csharp-aesthetic-architecture — descartar

- Código: 10 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório contém 10 arquivos, todos Markdown/licença, e zero bytes de código em qualquer linguagem — `README.md` · `README.md`
✗ É um pacote de skill/documento de instruções, não uma biblioteca ou ferramenta executável — `SKILL.md` · `SKILL.md`
✗ Conteúdo é guia de arquitetura em C#, sem mecanismo implementado — `references/architecture.md` · `references/architecture.md`
✗ Checklists de revisão de código em texto, sem automação — `references/review-checklist.md` · `references/review-checklist.md`
✗ Padrões EF Core documentados, sem código que o zylos (SQLite/Rust) possa reaproveitar — `references/efcore-patterns.md` · `references/efcore-patterns.md`
✗ Licença MIT e documento de privacidade, mas nenhuma implementação associada — `LICENSE.md` · `LICENSE.md`

### chenglou/pretext — descartar

- Código: 211 arquivos, 152 KB; linguagens: ts 71 arq., h 3 arq., cpp 2 arq., sh 1 arq., swift 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Prepara e quebra texto em linhas com layouts independentes de contexto (prepare/layout) e API de stream de linhas — `harness/bench/lib.ts` · `layoutNextLineRange`
✓ Módulo central de análise de segmentos de texto com classificação de quebras (espaço, soft hyphen, hard break) — `src/analysis.ts` · `SegmentBreakKind`
✓ Executa trabalhos de gravação/previsão de layout em navegadores reais (Chrome, Firefox, WebKit) com servidor local e watchdog — `harness/run.ts` · `serveJob`
✓ CLI de harness com comandos record/check/gate/bench/repin para validar previsões contra gravações de navegadores — `harness/cli.ts` · `parseArgs`
✓ Host nativo WebKit em Swift para gravar layout sem abrir janelas do Safari do usuário — `harness/webkit-host/main.swift` · `HostWindow`
✓ Bench comparativo de builds com sessões em navegadores em segundo plano e relatório de resultados — `harness/bench/run.ts` · `benchBundle`
✓ Dados de quebra de linha extraídos dos motores dos navegadores (Chrome, Firefox, Safari) embutidos no código gerado — `scripts/generate-engine-break-data.ts` · `generate-engine-break-data`
✓ Demo de layout masonry com medição de texto via a própria biblioteca — `pages/demos/masonry/index.ts` · `computeLayout`

### chenlei1700/obsidian-sync — descartar

- Código: 8 arquivos, 14 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Sincroniza arquivos .md e .pdf para o vault do Obsidian com detecção automática do vault pelo obsidian.json (Windows/macOS/Linux) — `skills/obsidian-sync/scripts/sync_to_obsidian.py` · `detect_vault_dir`
✓ Dois modos de sincronização: symlink (move para o vault e cria link no projeto) ou cópia simples — `skills/obsidian-sync/scripts/sync_to_obsidian.py` · `execute_actions`
✓ Achata caminhos de diretórios multi-nível usando hífens para evitar aninhamento no vault — `skills/obsidian-sync/scripts/sync_to_obsidian.py` · `flatten_path`
✓ Usa manifest JSON com registro de arquivos sincronizados e timestamp da última execução; faz backup se corrompido — `skills/obsidian-sync/scripts/sync_to_obsidian.py` · `load_manifest`
✓ Compara mtime para pular arquivos que já estão atualizados (código real, sem stubs) — `skills/obsidian-sync/scripts/sync_to_obsidian.py` · `compute_actions`
✓ Exclui diretórios padrão (.git, node_modules, build, dist) e nome de arquivo CLAUDE.md — `skills/obsidian-sync/scripts/sync_to_obsidian.py` · `is_excluded`

### chintanpatel24/flint — descartar

- Código: 66 arquivos, 118 KB; linguagens: tsx 18 arq., ts 10 arq., ps1 3 arq., sh 3 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F22 (22.1–22.5, embeddings ONNX e busca híbrida), F19 (desktop), F28A (provedores locais/Ollama), 35.8 (contexto em camadas) já cobrem com muito mais profundidade

✓ Agente local em Python/Flask que chama Ollama e responde por SSE, sem embeddings nem índice vetorial — `agent/agent.py` · `build_memory`
✓ Recuperação de contexto por contagem de palavras-chave e grafo de wikilinks, não busca semântica — `agent/agent.py` · `concise_note_reply`
✓ Cliente de múltiplos provedores via chamadas HTTP diretas a OpenAI, Gemini e Claude com requests — `agent/agent.py` · `call_claude`
✓ Estado do vault inteiro persistido em localStorage do navegador, não em banco — `src/store.tsx` · `saveState`
✓ Edição de notas pelo modelo via ações JSON (create/update/rename/delete) aplicadas no reducer — `src/components/AIChat.tsx` · `applyAIActions`
✓ App desktop em Electron que faz spawn do agente Python como processo filho — `electron/main.cjs` · `startAgent`
✓ UI de notas estilo Obsidian com grafo, canvas e paleta de comandos em React — `src/App.tsx` · `CommandPalette`
✓ Tipos de domínio definem Note/Vault/AIAction para app de notas, sem conceito de agente de IA — `src/types.ts` · `AppState`

### chucks-ai/claude — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem nenhum byte de código em nenhuma linguagem (0 KB, linguagens: nenhuma) — `README.md` · `README`
✗ Manifesto de marketplace do Claude Code, apenas metadados JSON de plugin — `.claude-plugin/marketplace.json` · `marketplace`
✗ Configuração de plugin com referência a servidores MCP, sem implementação — `plugins/chucks/mcp-servers.json` · `mcp-servers`
✗ Skill em Markdown puro (construtor de encontros de RPG), sem lógica executável — `plugins/chucks/skills/encounter-builder/SKILL.md` · `SKILL`
✗ Skill de consulta ao SRD em Markdown, conteúdo documental — `plugins/chucks/skills/srd-lookup/SKILL.md` · `SKILL`
✗ Definição de plugin só com metadados, sem código fonte — `plugins/chucks/.claude-plugin/plugin.json` · `plugin`

### cjgl23/claude-memory-bank-plugin — descartar

- Código: 13 arquivos, 3 KB; linguagens: sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (o tema de memória é coberto por F22/34.20, mas este código não contribui com nada além de um hook de lembrete por mtime)

✓ É um hook Stop que compara datas de modificação: se houver arquivo de projeto mais novo que o último arquivo do memory-bank, emite decisão de bloqueio pedindo atualização de activeContext.md e progress.md — `scripts/memory-bank-hook.sh` · `NEWER_FILES`
✓ Sai silenciosamente se não existir o diretório ./memory-bank, tratando só projetos que seguem essa convenção — `scripts/memory-bank-hook.sh` · `memory-bank`
✓ Honra o flag stop_hook_active do payload JSON para evitar laço infinito de bloqueios repetidos — `scripts/memory-bank-hook.sh` · `stop_hook_active`
✓ Usa find -newer contra o arquivo .md mais recente do memory-bank (via LATEST_MB com find -exec ls -t), ignorando .git, node_modules, dist e afins — `scripts/memory-bank-hook.sh` · `LATEST_MB`
✓ Escapa a lista de arquivos alterados (remove caracteres de controle, escapa barra invertida e aspas) antes de embutir na resposta JSON de bloqueio — `scripts/memory-bank-hook.sh` · `FILES_LIST`
✗ Tem um teste Python cobrindo o hook e um skill que apenas documenta a prática do memory-bank — `tests/test_hook.py` · `test_hook`
✗ É empacotado como plugin do Claude Code (plugin.json) com CI de GitHub Actions — `.claude-plugin/plugin.json` · `plugin.json`

### clankercode/claude-inject-idle-time — descartar

- Código: 57 arquivos, 17 KB; linguagens: js 17 arq., sh 2 arq.; licença detectada: LICENSE: This work is dual-licensed under the Unlicense and CC0 1.0 Universal. You may choose either license. (modelo: Unlicense ou CC0 1.0 (dupla, escolha do usuário))
- Serve ao zylos: A ideia de mostrar ao agente quanto tempo ocioso passou desde o último turno é uma microideia de prompt/harness que, no máximo, tangencia 37.3 (ganchos do laço do agente); nada do código Node.js seria reaproveitado no zylos.
- Já no plano: 37.3 (ganchos do laço do agente) e 32.7/35.5 (check-ins proativos e acordar por contexto) já cobrem a parte útil; estado persistente por sessão é 18.x

✓ Injeta bloco de timing com ociosidade desde a última parada no contexto do agente — `src/format.js` · `formatTimingBlock`
✓ Mensagem de sistema com tempo decorrido formatado (s/m/h/d) só acima de um limite — `src/format.js` · `formatIdleSystemMessage`
✓ Estado por sessão persistido em JSON com lock de arquivo, gravação atômica via temp+rename e quarentena de arquivo corrompido — `src/state.js` · `writeSessionStateAtomically`
✓ Timestamp da última resposta gravado atomicamente por sessão — `src/last-response.js` · `writeLastResponse`
✓ Sanitização do ID de sessão contra path traversal — `src/sanitize.js` · `sanitizeSessionId`
✓ Configuração carregada de config.json com validação e cache — `src/config.js` · `loadConfig`
✓ Hooks registrados (stop, user prompt submit, pre-compact) como scripts Node — `hooks/hooks.json` · `hooks`
✓ Log JSONL por sessão com escrita atômica — `src/log.js` · `appendEntry`

### clientio/jointjs-claude-playground — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém apenas arquivos Markdown de skills e templates, sem nenhum arquivo de código executável — `README.md` · `jointjs-claude-playground`
✓ Diretório de skills com SKILL.md e template Markdown para construção de canvas, sem implementação — `skills/canvas-builder/templates/canvas-builder.md` · `canvas-builder`
✗ Skill de mapa de código cujo template é apenas documentação de biblioteca de grafos — `skills/codemap/templates/graph-library.md` · `graph-library`
✗ Skill de exploração de dados sem código, só template descritivo — `skills/data-explorer/templates/data-explorer.md` · `data-explorer`
✗ Manifesto de plugin Claude que apenas referencia as skills, sem lógica — `.claude-plugin/plugin.json` · `claude-plugin`

### codecov/codecov-action — descartar

- Código: 25 arquivos, 4 KB; linguagens: py 4 arq., ts 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa apenas uma calculadora de exemplo com operações aritméticas básicas — `app/calculator.py` · `Calculator`
✓ Testes de unidade da calculadora de demo, sem lógica de cobertura real — `app/test_calculator.py` · `test_divide`
✓ Gera CHANGELOG.md lendo src/version e listando PRs mesclados via gh CLI — `changelog.py` · `update_changelog`
✓ Código TypeScript de demo com funções cobertas e não cobertas para exemplificar relatório de cobertura — `demo/coverage-test/coverage.ts` · `Coverage`
✗ Ponto de entrada da Action é o action.yml (wrapper de shell), sem lógica de análise — `dist/codecov.sh` · `codecov.sh`

### codyhxyz/first-principles-review — descartar

- Código: 13 arquivos, 0 KB; linguagens: mjs 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: F37.17 (revisão de código sob pedido) já cobre revisão; o 37.12 cobre skills — nada aqui além de prompt

✓ O único arquivo .mjs é configuração de renderização de imagem de card de marketing, exportando um objeto default — `marketing/og.config.mjs` · `default`
✓ Sem nenhum arquivo Rust ou fonte lógica: 13 arquivos totais, apenas 1 .mjs, tamanho de código ~0 — `README.md` · `README`
✗ Repositório é um plugin do Claude com manifestos de marketplace, sem código executável além de um config de OG image — `.claude-plugin/plugin.json` · `plugin`
✗ A entrega central é uma skill em Markdown (prompt de revisão de código 'top-down'), não um mecanismo em código — `skills/first-principles-review/SKILL.md` · `SKILL.md`
✗ Inclui scripts de demonstração (tape/vhs e shell) para sessão demo, não lógica de produto — `docs/demo-session.sh` · `demo-session`

### context-link/context-link-plugin — descartar

- Código: 10 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Os comandos são arquivos Markdown, não código executável — `commands/get-context.md` · `get-context`
✓ Nenhum arquivo de código central foi encontrado nos trechos (nenhum arquivo de código encontrado) — `commands/update-memory.md` · `update-memory`
✗ A árvore contém apenas arquivos .md e um plugin.json, sem nenhuma linguagem de programação (bytes de código: nenhuma) — `.claude-plugin/plugin.json` · `plugin.json`
✗ As skills são definições em Markdown para prompts, não implementação — `skills/save-memory/SKILL.md` · `SKILL.md`
✗ Não há arquivo de licença no repositório — `README.md` · `README.md`
✗ O tamanho total do repositório em código é 0 KB, confirmando ausência de implementação — `CONNECTORS.md` · `CONNECTORS.md`

### context-link/email-triage-plugin — descartar

- Código: 24 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Instruções específicas para Gmail em Markdown, sem código de integração — `plugins/email-triage/skills/triage-email/gmail.md` · `gmail`
✓ Comando de triagem definido como prompt em Markdown, não como ferramenta executável — `plugins/email-triage/commands/triage-emails.md` · `triage-emails`
✓ Skill de memória apenas documentada; sem motor de memória/RAG em código — `plugins/email-triage/skills/update-memory/SKILL.md` · `update-memory`
✗ Árvore contém apenas .md, .json, .html e imagens; nenhuma linguagem de programação com bytes de código — `README.md` · `nenhum símbolo de código presente`
✗ Skills de triagem de e-mail definidas só como instruções em Markdown (SKILL.md), sem lógica implementada — `plugins/email-triage/skills/triage-email/SKILL.md` · `SKILL`
✗ Manifesto de plugin para marketplace do Claude Code, apenas metadados — `plugins/email-triage/.claude-plugin/plugin.json` · `plugin.json`
✗ Dependência de conectores externos descrita em documento, sem implementação — `plugins/email-triage/CONNECTORS.md` · `CONNECTORS`
✗ Sem arquivo de licença no repositório — `.gitignore` · `.gitignore`

### cosmos/ibc-go — descartar

- Código: 1902 arquivos, 82 KB; linguagens: go 590 arq., sh 11 arq., py 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Roteador de módulos IBC v2 que mapeia portID (direto e por prefixo) para callbacks IBCModule — `modules/core/api/router.go` · `AddPrefixRoute`
✓ Roteador de clientes leves por tipo de cliente com registro e busca de módulo — `modules/core/02-client/types/router.go` · `GetRoute`
✓ App de simulação que monta a stack Cosmos com keepers de IBC, ICA, transfer, packet-forward e rate-limit — `simapp/app.go` · `NewSimApp`
✓ Ferramenta CLI que analisa AST de testes Go e gera a matriz JSON de jobs E2E do GitHub Actions — `cmd/build_test_matrix/main.go` · `getGithubActionMatrixForTests`
✓ Interface de roteamento de mensagens do módulo GMP (ADR 031) — `modules/apps/27-gmp/types/router.go` · `MessageRouter`
✓ Interfaces MessageRouter e QueryRouter para consulta gRPC do ICA — `modules/apps/27-interchain-accounts/types/router.go` · `QueryRouter`

### craigsdennis/vanilla-chat-workers-ai — descartar

- Código: 16 arquivos, 8 KB; linguagens: js 2 arq., tsx 2 arq., ts 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Hono em Workers que expõe POST /api/chat e chama o modelo via c.env.AI.run com stream: true, com loop de até 3 tentativas — `src/index.tsx` · `app.post`
✓ Consome o stream SSE do provedor com EventSourceParserStream e retransmite apenas o texto dos tokens, descartando [DONE] — `src/index.tsx` · `EventSourceParserStream`
✓ Injeta a mensagem de sistema do cliente como unshift({ role: "system" }) no array de mensagens — `src/index.tsx` · `messages.unshift`
✓ Interface de chat renderizada no servidor com histórico, campo de mensagem e seletor de modelo/system message — `src/index.tsx` · `renderer`
✓ Template HTML base via jsxRenderer que carrega markdown-it e highlight.js de CDN — `src/renderer.tsx` · `jsxRenderer`
✓ Streaming de resposta ao navegador via streamText do hono/streaming — `src/index.tsx` · `streamText`
✓ Configuração de dev/build do worker com adaptador Cloudflare para Vite — `vite.config.ts` · `defineConfig`

### crossbeam-rs/crossbeam — descartar

- Código: 181 arquivos, 39 KB; linguagens: rs 83 arq., sh 9 arq., go 1 arq., py 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE por subcrate; sem LICENSE na raiz))
- Serve ao zylos: nada
- Já no plano: não

✓ Crate raiz reexporta utilitários de concorrência: canais MPMC, deques work-stealing, filas, epoch GC, Parker, ShardedLock, WaitGroup, Backoff, CachePadded e thread::scope — `src/lib.rs` · `scope`
✓ Canais multi-produtor multi-consumidor com bounded/unbounded, select! e canais after/tick/never — `crossbeam-channel/src/lib.rs` · `unbounded`
✓ Deque concorrente work-stealing com Injector, Worker e Stealer para schedulers de tarefas — `crossbeam-deque/src/lib.rs` · `steal_batch_and_pop`
✓ Reclamação de memória baseada em épocas com ponteiros atômicos, pinning e defer de dealocação — `crossbeam-epoch/src/lib.rs` · `pin`
✓ Filas MPMC limitada (ArrayQueue) e ilimitada por segmentos (SegQueue) — `crossbeam-queue/src/lib.rs` · `ArrayQueue`
✓ Mapa/conjunto concorrente lock-free por skip list com reclamation via crossbeam-epoch — `crossbeam-skiplist/src/lib.rs` · `SkipMap`
✓ Primitivas de sincronização: Parker, ShardedLock, WaitGroup, plus Backoff e CachePadded — `crossbeam-utils/src/lib.rs` · `ShardedLock`

### crypto-org-chain/chain-main — descartar

- Código: 481 arquivos, 65 KB; linguagens: go 181 arq., py 42 arq., sh 12 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ App Cosmos SDK com keepers de staking, bank, IBC, NFT e inflation, sem nada de memória ou RAG — `app/app.go` · `ChainApp`
✓ Handler de ante com decorators de transação blockchain (taxa, assinatura, sequência) — `app/ante.go` · `NewAnteHandler`
✓ CLI em cobra do daemon chain-maind com comandos de query/tx de blockchain — `cmd/chain-maind/app/app.go` · `NewRootCmd`
✓ Export de estado e validators para genesis de blockchain — `app/export.go` · `ExportAppStateAndValidators`
✓ Suite de teste inicializa ChainApp com InitChain/FinalizeBlock do ABCI — `testutil/app.go` · `SetupWithDBAndOpts`
✓ Comandos CLI de transferência IBC de NFT — `x/nft-transfer/client/cli/cli.go` · `NewTxCmd`
✓ Store customizada MemIAVL (cronos-store) para estado versionado de blockchain — `app/app.go` · `SetupMemIAVL`
✗ Testes de integração em Python de rede blockchain (staking, slashing, IBC) — `integration_tests/test_staking.py` · `conftest`

### crytic/echidna — descartar

- Código: 326 arquivos, 10 KB; linguagens: sh 9 arq., py 1 arq., c 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada — é um fuzzer de contratos inteligentes em Haskell com CI de build; sem mecanismo de memória/RAG ou agente reaproveitável em Rust para o zylos.
- Já no plano: não

✓ Script wrapper que instala e seleciona a versão do compilador Solidity via solc-select antes de executar o programa alvo com os argumentos passados — `docker/solc-install.py` · `os.execv`
✓ Tabela de símbolos extras do RTS para permitir build estático musl do interpretador GHC (contorna falha do alocador ao carregar código Template Haskell) — `nix/iserv-symbols.c` · `rtsExtraSyms`
✓ Script de release que relinka a biblioteca do fuzzer no macOS com install_name_tool, embutindo RPATH e corrigindo dependências de libsecp256k1, libff e libgmp — `.github/scripts/build-macos-release.sh` · `fix_path`
✓ Script de CI que clona e compila a libff (v0.2.1) com CMake, com ajustes por plataforma (macOS compartilhada, Windows via toolchain GHC) — `.github/scripts/install-libff.sh` · `ARGS`
✓ Script que instala múltiplas versões do solc (0.4.25 a 0.7.5) para a matriz de testes — `.github/scripts/install-solc.sh` · `fetch_all`
✗ A árvore mostra módulos de fuzzing simbólico e workers em Haskell (SymExec, Worker/Fuzz, Shrink, Corpus) e um servidor MCP para o fuzzer, mas nenhum desses arquivos centrais tem trecho de código no resumo; o domínio é verificação de contratos Ethereum, não agentes de IA genéricos — `lib/Echidna/SymExec/Verification.hs` · `não disponível no trecho`

### curl/curl-fuzzer — descartar

- Código: 852 arquivos, 141 KB; linguagens: cc 100 arq., h 70 arq., py 23 arq., sh 14 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Define alvos de fuzzing libFuzzer por protocolo (HTTP, HTTPS, FTP, MQTT, WebSocket etc.) via binários dedicados — `src/curl_fuzzer_tools/compare_fuzzers.py` · `DEFAULT_TARGETS`
✓ Constrói snapshots de corpus deduplicados endereçados por conteúdo (SHA-256) a partir de diretórios, ZIPs ou arquivos — `src/curl_fuzzer_tools/fuzzer_corpus.py` · `CorpusSnapshotBuilder`
✓ Compara binários de fuzzer com corpus fixo, parseando saída do libFuzzer e exportações llvm-cov para métricas de cobertura — `src/curl_fuzzer_tools/compare_fuzzers.py` · `parse_source_coverage_export`
✓ Busca e grafica históricos de cobertura pública do OSS-Fuzz em CSV/SVG — `src/curl_fuzzer_tools/coverage_history.py` · `collect_history`
✓ Servidores mock de protocolo para fuzzing (FTP, SMTP, TLS, WebSocket, HTTP/3 etc.) — `proto_fuzzer/mock_server.h` · `mock_server`
✓ Gera matriz de CI com shards balanceados por tamanho dos alvos de fuzzing — `src/curl_fuzzer_tools/generate_matrix.py` · `create_shards`
✓ Seleciona corpus HTTP/2 com base em http_version=5 e escreve manifest reprodutível com hashes — `src/curl_fuzzer_tools/bootstrap_http2_corpus.py` · `bootstrap`
✓ Gera página HTML interativa para decodificar arquivos de corpus usando protobuf.js embutido — `src/curl_fuzzer_tools/generate_decoder_html.py` · `generate_html`

### cyberboysumanjay/inshorts-news-api — descartar

- Código: 12 arquivos, 4 KB; linguagens: py 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Wrapper Flask com uma única rota GET /news que repassa o parâmetro category para getNews e devolve JSON — `app.py` · `news`
✓ Arquivo main.py duplicado de app.py byte a byte (mesma app Flask, mesma rota e mesma secret_key fixa) — `main.py` · `app`
✓ getNews faz scraping via requests da API interna de inshorts.com com headers de navegador copiados — `inshorts.py` · `getNews`
✓ Constrói dicionário manual de notícias com campos título, conteúdo, autor e URL, com id gerado por uuid — `inshorts.py` · `newsDictionary`
✓ Conversão de timestamp para fuso Asia/Kolkata com pytz apenas para exibição — `inshorts.py` · `dt_ist`
✓ Não há banco, embeddings, índice vetorial, memória ou qualquer mecanismo de RAG no repositório — `inshorts.py` · `getNews`

### cyclebottom/risk-skill — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório contém apenas 4 arquivos, todos documentação ou manifesto, com zero bytes de código em qualquer linguagem — `README.md` · `marketplace.json`
✗ O arquivo central é uma definição de skill em Markdown (prompt/instruções), não um mecanismo executável — `skills/crypto-risk/SKILL.md` · `SKILL.md`
✗ Há manifesto de plugin do Claude para distribuição no marketplace, indicando que é conteúdo de prompt, não biblioteca — `.claude-plugin/plugin.json` · `plugin.json`
✗ Não há arquivo de licença no repositório — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Nenhuma função, struct ou módulo Rust existe no trecho; o resumo declara 'nenhum arquivo de código encontrado' — `skills/crypto-risk/SKILL.md` · `SKILL.md`

### cyrealtype/lora-cyrillic — descartar

- Código: 71 arquivos, 15 KB; linguagens: py 5 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: OFL v1.1 (arquivo OFL.txt presente; sem LICENSE dedicado))
- Serve ao zylos: nada
- Já no plano: não

✓ Script de build apenas invoca o gftools builder do Google Fonts para gerar os arquivos da fonte — `build.sh` · `gftools`
✓ Scripts Python da documentação desenham imagens de amostra da fonte usando drawbot_skia e fontTools — `documentation/image1.py` · `draw_main_text`
✓ Script de personalização do template ajusta URLs do README, gera OFL.txt e fixa dependências via pip freeze — `scripts/customize.py` · `repo_url`
✓ Parser YAML mínimo que extrai nome da família e caminhos das fontes do config.yaml — `scripts/read-config.py` · `argparse`
✓ Baixa um plist de filtro de glifos do repositório glyphsets do Google Fonts — `scripts/update-custom-filter.py` · `requests`
✗ Árvore contém apenas binários de fonte (otf/ttf/woff2), fontes de desenho (.glyphs, .ufo.json) e documentação HTML/PDF, sem qualquer módulo de RAG, embeddings ou memória — `fonts/variable/Lora[wght].ttf` · `Lora`

### daac-tools/daachorse — descartar

- Código: 35 arquivos, 165 KB; linguagens: rs 16 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE presentes))
- Serve ao zylos: Nada diretamente. É uma dependência de baixo nível de casamento de padrões; no máximo poderia acelerar busca lexical de termos no RAG (F22.3 BM25 já usa FTS5 do SQLite), o que não justifica assimilação.
- Já no plano: não

✓ Implementa automato de Aho-Corasick com estrutura double-array compacta (12 bytes por estado) e busca linear de múltiplos padrões — `src/bytewise.rs` · `DoubleArrayAhoCorasick`
✓ Versão charwise otimizada para caracteres multibyte (CJK) usando pontos de código Unicode em vez de bytes — `src/charwise.rs` · `CharwiseDoubleArrayAhoCorasick`
✓ Constrói o double-array colocando grupos de irmãos por peso de acesso, com PGO opcional via corpus (src/build_helper.rs Profile) — `src/build_helper.rs` · `BuildHelper`
✓ Constrói a NFA esparsa do Aho-Corasick com falhas e saídas antes da colocação no double-array — `src/nfa_builder.rs` · `NfaBuilder`
✓ Pré-filtro de candidatos baseado em 2-gramas para pular trechos do haystack sem nenhum padrão — `src/bytewise.rs` · `PrefilterGate`
✓ Serializa e desserializa o automato em bytes, com variante insegura rápida para automatos próprios — `src/serializer.rs` · `Serializable`
✓ API de busca padrão, leftmost-first/leftmost-longest e sobreposta com valores associados aos padrões — `src/lib.rs` · `MatchKind`
✓ Crate no_std com feature alloc, sem qualquer código de memória, embeddings, índice vetorial ou RAG — `src/lib.rs` · `DoubleArrayAhoCorasickBuilder`

### danielagallardoio/blueprint-trigger — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém só 4 arquivos, todos JSON de manifesto ou Markdown, sem nenhum fonte — `README.md` · `blueprint-trigger`
✓ Manifesto de plugin do Claude (marketplace), não biblioteca nem crate Rust — `.claude-plugin/marketplace.json` · `marketplace`
✗ Manifesto de plugin individual do Claude — `.claude-plugin/plugin.json` · `plugin`
✗ Único conteúdo útil é um skill em Markdown para o Claude, não mecanismo executável — `skills/blueprint-trigger/SKILL.md` · `SKILL.md`

### danni-ke/memoorb — descartar

- Código: 14 arquivos, 22 KB; linguagens: py 2 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada em código; a ideia de busca híbrida com rerank e citações por página já está coberta e de forma mais avançada no F22 (22.1-22.7) do plano.
- Já no plano: F22 (22.1 a 22.7: embeddings locais, índice vetorial, busca híbrida, fatiamento, citações no chat), parcialmente 34.20

✓ Pipeline RAG clássico com LangChain: embeddings BAAI/bge-m3, vector store Chroma e ConversationalRetrievalChain — `app.py` · `qa_chain`
✓ Rerank com CrossEncoder (bge-reranker-base) sobre pool de 40 candidatos — `app.py` · `rerank`
✓ Retriever customizado com filtro de score mínimo (0.28) e fallback de mínimo de 3 documentos — `app.py` · `ThresholdRerankRetriever`
✓ Roteiro de ingestão de livros (PDF/EPUB/HTML/DOC) com atualização incremental comparando lista de arquivos em JSON — `ingest.py` · `ingest`
✓ Fatiamento com RecursiveCharacterTextSplitter (chunk 1000/overlap 200) — `ingest.py` · `splitter`
✓ Recusa forçada por gatilhos de texto na resposta e citações formatadas com página — `app.py` · `format_refs`
✓ UI Gradio com histórico de chat em memória buffer — `app.py` · `answer_question`

### dao-ailab/flash-attention — descartar

- Código: 1124 arquivos, 123 KB; linguagens: py 185 arq., h 43 arq., cpp 12 arq., hpp 12 arq., sh 6 arq.; licença detectada: BSD (modelo: BSD-3-Clause (mais licenças de submódulos vendidos, ex. CUTLASS))
- Serve ao zylos: nada — o zylos é Rust de aplicação (gateway, agentes, RAG local com ONNX/sqlite-vec); kernels de atenção CUDA não se integram em nenhum item do plano. No máximo o gateway poderia chamar flash-attn via provedores externos, mas isso já é papel do vLLM/llama.cpp (F28A).
- Já no plano: não — categoria MEMORIA_E_RAG do antigo roteiro era errada; o RAG do zylos (F22: embeddings ONNX, sqlite-vec, BM25 híbrido) não usa attention kernels e nada do índice cobre ou precisaria disto.

✓ Implementa kernels CUDA de atenção com templates gerados por script para cada hdim/arquitetura SM80 — `csrc/flash_attn/src/flash_fwd_hdim128_bf16_causal_sm80.cu` · `flash_fwd_launch_template.h`
✓ API C++/PyTorch que expõe as funções de atenção via extensão CUDA — `csrc/flash_attn/flash_api.cpp` · `mha_varlen_fwd`
✓ Backend alternativo em Python/CUTLASS DSL com interface pública de atenção — `flash_attn/cute/interface.py` · `flash_attn_func`
✓ Benchmarks comparando backends (fa2, fa3, cuDNN, SDPA) em TFLOPS — `benchmarks/benchmark_attn.py` · `setup_fa2`
✓ Build complexo com gencodes CUDA por versão de toolkit e submódulos cutlass/composable_kernel — `setup.py` · `add_cuda_gencodes`
✓ Utilitários de padding/varlen para BERT e embeddings rotativos, camadas de modelo — `flash_attn/bert_padding.py` · `pad_input`
✓ Suíte de treino/avaliação com Hydra em configs, não relacionada a RAG — `training/run.py` · `main`
✓ Nota de debug de hazard de racecheck com reprodução mínima em CUTLASS DSL, específica de GPU — `AI/racecheck_repro_1d_bulk.py` · `kernel`

### davea42/libdwarf-code — descartar

- Código: 605 arquivos, 57 KB; linguagens: c 193 arq., h 127 arq., cc 6 arq., sh 5 arq., py 3 arq.; licença detectada: BSD (modelo: BSD (com partes GPL no dwarfdump))
- Serve ao zylos: nada
- Já no plano: não

✓ Ferramenta de linha de comando que imprime seções DWARF de um binário (abbrevs, linhas, frames, loclists, ranges) — `src/bin/dwarfdump/print_frames.c` · `print_frames`
✓ Mapa endereço→nome implementado com árvore tsearch para o dwarfdump — `src/bin/dwarfdump/dd_addrmap.c` · `addr_map_insert`
✓ Gerador de código que emite a função dwarf_language_version_data a partir de tabela de linguagens DW_LNAME — `src/bin/buildDW_LNAME/buildlname.c` · `write_new_query_function`
✓ Tabela de dados com nomes/valores de DW_LNAME de linguagens (C, Rust, Zig, etc.) — `src/bin/buildDW_LNAME/dwarf_lname_data.h` · `lnsix`
✓ Validador que percorre dwarf.h conferindo continuidade dos valores DW_LANG — `src/bin/checkDW_LANG/checklangname.c` · `check_if_dw_lang_complete`
✓ Gerador de tabelas de caracteres seguros/sanitizados usados na saída do dwarfdump — `src/bin/builduritable/uritablebuild.c` · `print_sanitize_entry`
✓ Construtor da tabela atributo→form-class usada pelo dwarfdump para checagem attr/form — `src/bin/attr_form/attr_form_build.c` · `main`
✗ Biblioteca C que decodifica seções DWARF de binários, com fuzzers dedicados a cada estrutura (aranges, frame, loclists, dnames etc.) — `fuzz/fuzz_die_cu_attrs.c` · `fuzz_die_cu_attrs`

### david-mazig/project-pilot — descartar

- Código: 28 arquivos, 43 KB; linguagens: js 11 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Muito pouco: as ideias de rastro de mudanças, verificação de teste que vira estado 'Verified' e proteção/restauração de arquivos críticos já aparecem no plano (34.2, 37.3, 35.1) em arquitetura Rust própria. O parser multi-runner de saída de testes (post-test.js) é o único trecho talvez inspirador para o avaliador do noturno, mas é trivial reescrever.
- Já no plano: 34.2, 34.5, 35.1, 37.3, 37.5

✓ Detecta tipo de projeto, linguagens e histórico git lendo arquivos e o diretório .git sem shell, sugerindo tier de complexidade — `scripts/detect.js` · `EXT_TO_LANG`
✓ Registra comandos Bash executados em um ledger com contador de pendências para síntese posterior — `scripts/log-bash.js` · `LEDGER`
✓ Registra edições de arquivos e emite aviso imediato (exit 2) quando o arquivo bate com padrão de caminho crítico com invariante — `scripts/log-change.js` · `CRITICAL_PATHS`
✓ Tira snapshot de .pilot/ e CLAUDE.md antes de cada comando Bash, pulando comandos só de leitura — `scripts/pre-bash.js` · `takeSnapshot`
✓ Restaura .pilot/ e CLAUDE.md de snapshots locais ou no cache do usuário após comando que os apagou — `scripts/post-bash-guard.js` · `tryRestore`
✓ Captura resultado de testes (pass/fail, features, testes falhando) parseando saída de runners como jest, vitest, pytest, go test e cargo test — `scripts/post-test.js` · `parseTestOutput`
✓ Conta mudanças não sintetizadas antes da compactação do contexto e avisa — `scripts/pre-compact.js` · `unsynthCount`
✓ Registra arquivos criados no onboarding, marca .last-synthesis e remove a flag .onboarding — `scripts/finalize.js` · `EXPECTED`

### daxgoon/tula — descartar

- Código: 65 arquivos, 49 KB; linguagens: sh 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É um pacote de qualidade de código para outras linguagens (Python/Go/Java/C++/JS) empacotado como skill do Claude Code; não contribui para memória/RAG, agentes nem infraestrutura Rust do zylos.
- Já no plano: não

✓ O orquestrador de CI detecta linguagens, roda scanners por linguagem e calcula score ponderado 0–1000 com perfis e limiar de PASS/WARN/FAIL — `scripts/ci.sh` · `get_yaml_value`
✓ Detecção de linguagem por contagem de extensões de arquivos, tratando repositórios só de docs como perfil 'docs' — `scripts/detect.sh` · `count_files`
✓ Scanner C/C++ que roda clang-tidy e cppcheck, normaliza severidades/categorias e faz varredura de padrões por grep — `scripts/scan-cpp.sh` · `run_pattern`
✓ Scanner de documentação que mede cobertura de docstrings Python via AST, seções do README e links internos quebrados — `scripts/scan-docs.sh` · `check_file_exists`
✓ Scanner Go que agrega golangci-lint, go vet, govulncheck e staticcheck em JSON unificado — `scripts/scan-go.sh` · `add_result`
✓ Scanner Java que integra SpotBugs, FindSecBugs, PMD, Checkstyle e OWASP Dependency-Check — `scripts/scan-java.sh` · `get_file_args`
✓ Instalação é só clonar o repo e criar link simbólico da skill do Claude Code, mais instalação de linters externos por linguagem — `install.sh` · `install_pkg`
✗ Regras e pesos de pontuação ficam em YAML declarativo, não em código — `rules/_scoring.yml` · `_scoring.yml`

### dev-gyus/claude-code-sync — descartar

- Código: 101 arquivos, 40 KB; linguagens: ts 18 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouca coisa: a ideia de sincronizar configurações/skills de agentes entre máquinas via Git e de escanear dados sensíveis antes de exportar são conceitos já presentes no plano (37.21 sessões portáteis, 35.7 filtro de dados sensíveis). O código é um wrapper fino de cópia de arquivos sobre git, sem motor de memória/RAG aproveitável.
- Já no plano: 37.21 (sessões portáteis), 35.7 (filtro de dados sensíveis), 35.6 (barreira de memória entre projetos)

✓ Motor de sincronização que clona/inicia o repo de sync, copia arquivos por módulo, grava metadados e faz add/commit/push — `src/sync-engine.ts` · `SyncEngine`
✓ Registry de 7 módulos embutidos (core-settings, skills, commands, memory, plugins, plans, full-backup) atrás de uma interface de mapeamento de arquivos — `src/modules/index.ts` · `getEnabledModules`
✓ Módulo de 'memória' que apenas copia arquivos de memória por projeto (MEMORY.md e pasta memory/) para o repo de sync, sem embedding nem busca — `src/modules/memory.ts` · `MemoryModule`
✓ Detecção de conflitos comparando buffers locais vs. remotos com status 'new'/'identical'/'conflict'/'local-only' — `src/modules/base-module.ts` · `detectConflicts`
✓ Scanner de dados sensíveis executado antes de todo push, com avisos por padrão/linha — `src/sync-engine.ts` · `scanFiles`
✓ Configuração YAML (.cc-sync.yml) com lista de exclusões padrão (jsonl, telemetria, sessões etc.), validação de forma e machine_id — `src/config.ts` · `validateConfig`
✗ CLI 'cync' com comandos init/push/pull/status que sincroniza configurações do Claude Code para um repositório Git remoto — `src/cli.ts` · `program.command('push')`

### django/django — descartar

- Código: 7105 arquivos, 62 KB; linguagens: py 915 arq., js 2 arq., sh 2 arq.; licença detectada: LICENSE: Copyright (c) Django Software Foundation and individual contributors. All rights reserved. (modelo: BSD 3-clause (Django Software Foundation))
- Serve ao zylos: nada
- Já no plano: não

✓ CLI do Django apenas invoca o sistema de management commands; não é CLI de agente — `django/__main__.py` · `execute_from_command_line`
✓ Motor de templates Django com loaders e context processors, sem RAG nem embeddings — `django/template/engine.py` · `Engine`
✓ Grafo de migrações de banco com DFS e detecção de ciclos, específico para migrações de schema — `django/db/migrations/graph.py` · `MigrationGraph`
✓ Changelist do admin com filtros de querystring e paginação, interface de admin web — `django/contrib/admin/views/main.py` · `ChangeList`
✓ Storage de arquivos em memória com árvore de nós de diretório, não é memória semântica de agente — `django/core/files/storage/memory.py` · `InMemoryStorage`
✓ Helpers de renderização e redirecionamento HTTP para views web — `django/shortcuts.py` · `get_object_or_404`
✓ Bootstrap do framework: configura settings, logging e registro de apps, não há daemon de agentes — `django/__init__.py` · `setup`

### dmlc/dlpack — descartar

- Código: 37 arquivos, 38 KB; linguagens: py 6 arq., h 2 arq., c 1 arq., cc 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Define a estrutura C canônica de troca de tensores entre frameworks, com versão de ABI, deleter e flags de somente leitura/cópia — `include/dlpack/dlpack.h` · `DLManagedTensorVersioned`
✓ Enumera tipos de dispositivo (CPU, CUDA, Vulkan, Metal, ROCm etc.) para alocação da memória do tensor — `include/dlpack/dlpack.h` · `DLDeviceType`
✓ Wrapper C++ de exemplo que empacota um DLTensor com alocação alinhada via posix_memalign — `contrib/dlpack/dlpackcpp.h` · `DLTContainer`
✓ Converte array NumPy em PyCapsule com DLManagedTensor sem cópia, gerenciando referências via deleter — `apps/numpy_dlpack/dlpack/from_numpy.py` · `from_numpy`
✓ Reconstrói um ndarray NumPy a partir do PyCapsule usando array_interface, sem copiar memória — `apps/numpy_dlpack/dlpack/to_numpy.py` · `to_numpy`
✓ Testes de estabilidade repetindo conversões de ida e volta 10.000 vezes para validar o ciclo de vida da memória — `apps/numpy_dlpack/test.py` · `test_from_numpy`

### dockur/windows — descartar

- Código: 121 arquivos, 316 KB; linguagens: sh 12 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada para memória/RAG; a única tangência é com execução em Windows, mas o zylos já cobre isso no F17 com executores nativos/WSL2 e não precisa de VMs Windows via Docker/QEMU.
- Já no plano: não

✓ Gera e valida arquivos de resposta unattended (Autounattend.xml) do Windows com xmlstarlet, incluindo variants eval/fallback e remoção de chaves de produto embutidas — `src/answer.sh` · `generateAnswerFile`
✓ Automatiza instalação de Windows 9x/95/98, montando MSBATCH.INF e imagem de sistema FAT a partir dos próprios arquivos de setup do ISO — `src/batch.sh` · `Win9xInstall`
✓ Mapeia aliases de versão (win11, ltsc, xp, reactos etc.) para IDs canônicos de imagem a partir de variáveis de ambiente — `src/define.sh` · `parseVersion`
✓ Configura display QEMU com GPU acelerada via DXVK/Vulkan, checando render nodes em /dev/dri e extensões VK_KHR/VK_EXT — `src/display.sh` · `vmvgaGpuSetup`
✓ Entry point que encadeia todos os módulos shell e executa o qemu-system-x86_64 com pipe nomeado para capturar a saída serial — `src/entry.sh` · `startQemu`
✓ Extrai metadados de imagens WIM via xpath (INDEX, EDITIONID, INSTALLATIONTYPE) para detectar versão/edição/idioma do ISO — `src/image.sh` · `detectVersion`

### docpler/docpler-python — descartar

- Código: 8 arquivos, 2 KB; linguagens: py 3 arq.; licença detectada: LICENSE: Elastic License 2.0  (modelo: Elastic License 2.0 (não é open source aprovada; restrições sobre serviço gerenciado))
- Serve ao zylos: nada
- Já no plano: não

✓ Apenas define extensões e MIME types aceitos para arquivos .hwp — `python/docpler/hwp.py` · `ACCEPTED_EXTENSIONS`
✓ Função de conversão HWP→Markdown que delega a um módulo compilado externo `_docpler` — `python/docpler/hwp.py` · `convert`
✗ Classe adaptadora que integra o conversor ao markitdown, checando extensão e mimetype do stream — `python/docpler/hwp.py` · `HwpConverter.accepts`
✗ Método que chama a conversão e retorna um DocumentConverterResult do markitdown — `python/docpler/hwp.py` · `HwpConverter.convert`
✗ Ponto de entrada do plugin que registra o conversor na instância do markitdown — `python/docpler/hwp.py` · `HwpConverterPlugin.register_converters`

### brettdavies/brett-gbrain-skillpack — indisponível

repositório inexistente ou privado

### codeabra/iai-personal-memory-engi — indisponível

repositório inexistente ou privado
