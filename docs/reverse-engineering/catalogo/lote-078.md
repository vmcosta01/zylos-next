# Catálogo — lote 078

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** descartar 33 · indisponível 17 · tempo do lote: 2 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [abseil/abseil-cpp](https://github.com/abseil/abseil-cpp) | descartar | Biblioteca padrão C++ (Abseil) sem qualquer relação com agentes de IA, gateway ou Rust; nada do código serve ao zylos. |
| 2 | [scipy/scipy](https://github.com/scipy/scipy) | descartar | Biblioteca científica numérica em Python/C (otimização, álgebra linear, sparse) sem qualquer relação com agentes de IA, gateway de modelos, MCP, ACP, sandbox ou coordenação de agentes. |
| 3 | [seanmonstar/try-lock](https://github.com/seanmonstar/try-lock) | descartar | Micro-crate de lock por AtomicBool sem qualquer relação com agentes de IA, gateway, MCP, RAG ou qualquer parte do escopo do zylos. |
| 4 | [sendbird/sendbird-uikit-react-native](https://github.com/sendbird/sendbird-uikit-react-native) | descartar | UI Kit de chat React Native para o SDK proprietário Sendbird; nada relacionado a agentes de IA, gateway, MCP, sandbox ou coordenação, e sem licença no repositório raiz. |
| 5 | [sergiobenitez/version_check](https://github.com/sergiobenitez/version_check) | descartar | Crate minúsculo e maduro que só detecta a versão/canal/data do rustc em build.rs; nada a ver com agentes de IA, gateway, sandbox ou qualquer parte do zylos. |
| 6 | [servo/rust-fnv](https://github.com/servo/rust-fnv) | descartar | Crate mínimo e maduro de hash FNV; útil como dependência, não como código a assimilar, e sem relação com nenhum eixo do zylos. |
| 7 | [shepmaster/twox-hash](https://github.com/shepmaster/twox-hash) | descartar | Biblioteca de hashing XXH32/64/3 pura em Rust, sem qualquer relação com agentes, gateway, RAG ou o domínio do zylos. |
| 8 | [shinpr/claude-code-workflows](https://github.com/shinpr/claude-code-workflows) | descartar | Quase todo o repositório é conteúdo em Markdown (prompts de agentes e skills); o único código real é um script de sincronização de plugins Claude Code, sem mecanismo aproveitável que o plano não cubra. |
| 9 | [simao-coutinho/claude-usage-statusline](https://github.com/simao-coutinho/claude-usage-statusline) | descartar | Script shell único de statusline para o Claude Code, sem relação com os componentes Rust do zylos. |
| 10 | [sirmalloc/ccstatusline](https://github.com/sirmalloc/ccstatusline) | descartar | Ferramenta em TypeScript para renderizar a linha de status do Claude Code no terminal (UI com widgets e powerline), sem mecanismo reaproveitável para as fases do zylos. |
| 11 | [skrub-data/skrub](https://github.com/skrub-data/skrub) | descartar | Biblioteca Python de feature engineering para dataframes (scikit-learn/pandas/polars), sem relação com agentes de IA, Rust ou UI/cockpit; nada aproveitável ao zylos. |
| 12 | [smol-rs/atomic-waker](https://github.com/smol-rs/atomic-waker) | descartar | Primitiva minúscula e madura (AtomicWaker extraída do futures) que o zylos usaria apenas como dependência de crates.io, não como código a garimpar nem mecanismo novo. |
| 13 | [smol-rs/fastrand](https://github.com/smol-rs/fastrand) | descartar | Crate genérico e minúsculo de RNG WyRand, sem qualquer mecanismo ligado a agentes/gateway/sandbox que o plano não cubra trivialmente como dependência comum. |
| 14 | [spire-rs/countio](https://github.com/spire-rs/countio) | descartar | Biblioteca mínima de contagem de bytes em I/O (wrapper Read/Write/Async), sem relação com agentes de IA nem com o zylos. |
| 15 | [srijs/rust-crc32fast](https://github.com/srijs/rust-crc32fast) | descartar | Código real e bem feito, mas é apenas uma biblioteca de checksum CRC32, sem relação com agentes de IA, gateway, sandbox, memória ou qualquer parte do zylos. |
| 16 | [storyyeller/stable_deref_trait](https://github.com/storyyeller/stable_deref_trait) | descartar | Crate minúsculo com dois marker traits de deref estável; não há mecanismo reaproveitável para agentes de IA e o problema já está resolvido pelo ecossistema Rust. |
| 17 | [suscom-lab/zeromerge](https://github.com/suscom-lab/zeromerge) | descartar | Código real, mas é um framework de pesquisa em Python/PyTorch para compressão de KV cache de LLMs (MergeKV) com benchmarks acadêmicos; nada reaproveitável para o zylos em Rust. |
| 18 | [tailwindlabs/tailwindcss](https://github.com/tailwindlabs/tailwindcss) | descartar | É um framework CSS (compilador Tailwind); nada do código serve aos agentes/gateway/cockpit do zylos. |
| 19 | [teddriggs/ident_case](https://github.com/teddriggs/ident_case) | descartar | Crate utilitário mínimo de conversão de maiúsculas e minúsculas de identificadores Rust, sem relação com agentes de IA; é uma dependência transitiva de bibliotecas como serde-derive, não um mecanismo reaproveitável ao plano |
| 20 | [tml-epfl/icl-alignment](https://github.com/tml-epfl/icl-alignment) | descartar | Pesquisa acadêmica em Python de alinhamento de LLMs via prompting (URIAL) para benchmarks de chat; Python/HF, sem relação com agentes em Rust do zylos. |
| 21 | [tokio-rs/bytes](https://github.com/tokio-rs/bytes) | descartar | Biblioteca madura de buffers de bytes (Bytes/BytesMut/Buf) sem relação com agentes de IA; não é DESIGN_E_UI e nada do plano depende de reimplementar buffers — no máximo seria dependência já usual do ecossistema Tokio. |
| 22 | [tokio-rs/tracing](https://github.com/tokio-rs/tracing) | descartar | Biblioteca de observabilidade madura e genérica (spans, subscribers, appender de log) que o zylos já consome como dependência; não traz mecanismo novo que o plano não cubra. |
| 23 | [trailofbits/test-fuzz](https://github.com/trailofbits/test-fuzz) | descartar | Ferramenta real e madura de fuzzing para Rust, mas o plano já cobre fuzzing no F26.2 com cargo fuzz e a licença AGPL inviabiliza dependência direta no zylos. |
| 24 | [unicode-rs/unicode-segmentation](https://github.com/unicode-rs/unicode-segmentation) | descartar | Biblioteca madura de segmentação Unicode (UAX#29) sem mecanismo novo a analisar; seria só uma dependência padrão, não um alvo de garimpo. |
| 25 | [unicode-rs/unicode-width](https://github.com/unicode-rs/unicode-width) | descartar | Biblioteca madura e focada de cálculo de largura de exibição Unicode (UAX #11), sem mecanismo novo que o plano do zylos já não cubra melhor como dependência trivial. |
| 26 | [uuid-rs/uuid](https://github.com/uuid-rs/uuid) | descartar | Biblioteca utilitária madura de geração/parsing de UUIDs; nenhuma relação com agentes, gateway, sandbox ou orquestração do zylos. |
| 27 | [vercel/geist-font](https://github.com/vercel/geist-font) | descartar | Repositório de fontes (arquivos de fonte e scripts Python de build tipográfico), sem qualquer código Rust ou mecanismo aplicável ao zylos. |
| 28 | [webdesus/fs_extra](https://github.com/webdesus/fs_extra) | descartar | Biblioteca genérica de operações de arquivo (copiar/mover com progresso), sem relação com agentes de IA nem com a categoria DESIGN_E_UI. |
| 29 | [wojtekmaj/react-pdf](https://github.com/wojtekmaj/react-pdf) | descartar | Biblioteca React para exibir PDFs no navegador; nada relacionado a agentes, gateway, CLI ou protocolos do zylos. |
| 30 | [ykdojo/paper-search](https://github.com/ykdojo/paper-search) | descartar | Dois scripts bash finos que embrulham a API pública do OpenAlex com curl+jq; sem Rust, sem biblioteca, sem mecanismo reaproveitável para o zylos. |
| 31 | [zcz718/paperradar](https://github.com/zcz718/paperradar) | descartar | Código Python real e bem escrito, mas é um pipeline de curadoria de papers científicos para Obsidian/Zotero, sem mecanismo reaproveitável para o zylos que o plano não cubra. |
| 32 | [zoom/videosdk-uitoolkit-android-sample](https://github.com/zoom/videosdk-uitoolkit-android-sample) | descartar | App Android de exemplo para UI toolkit de videochamada do Zoom Video SDK, sem relação com agentes de IA, gateway de modelos ou qualquer mecanismo do zylos. |
| 33 | [zoom/videosdk-web-sample](https://github.com/zoom/videosdk-web-sample) | descartar | App de exemplo oficial do Zoom Video SDK em React/TypeScript para chamadas de vídeo ao vivo; nada de agentes de IA, gateway, sandbox ou infraestrutura de agentes, e é demonstração de SDK de terceiros, não componente reaproveitável. |
| 34 | [ryansingman/arxiv2md](https://github.com/ryansingman/arxiv2md) | indisponível | repositório inexistente ou privado |
| 35 | [shilin/aether](https://github.com/shilin/aether) | indisponível | repositório inexistente ou privado |
| 36 | [srd/aether](https://github.com/srd/aether) | indisponível | repositório inexistente ou privado |
| 37 | [starbuck245/saas-founder-corpus](https://github.com/starbuck245/saas-founder-corpus) | indisponível | repositório inexistente ou privado |
| 38 | [tuda-hwai/compresskv](https://github.com/tuda-hwai/compresskv) | indisponível | clone falhou: fatal: unable to access 'https://github.com/tuda-hwai/compresskv.git/': The requested URL returned error: 403 |
| 39 | [webui/open-webui](https://github.com/webui/open-webui) | indisponível | repositório inexistente ou privado |
| 40 | [ymungerdev/claude-website-design-stack](https://github.com/ymungerdev/claude-website-design-stack) | indisponível | repositório inexistente ou privado |
| 41 | [zhuxiangyi/slopstop](https://github.com/zhuxiangyi/slopstop) | indisponível | repositório inexistente ou privado |
| 42 | [zoom/scribe-quickstart](https://github.com/zoom/scribe-quickstart) | indisponível | repositório inexistente ou privado |
| 43 | [zoom/videosdk-windows-dotnet-quickstart](https://github.com/zoom/videosdk-windows-dotnet-quickstart) | indisponível | repositório inexistente ou privado |
| 44 | [zoom/videosdk-zoom-ui-toolkit-angular-sample](https://github.com/zoom/videosdk-zoom-ui-toolkit-angular-sample) | indisponível | repositório inexistente ou privado |
| 45 | [zoom/videosdk-zoom-ui-toolkit-ios](https://github.com/zoom/videosdk-zoom-ui-toolkit-ios) | indisponível | repositório inexistente ou privado |
| 46 | [zoom/videosdk-zoom-ui-toolkit-javascript-sample](https://github.com/zoom/videosdk-zoom-ui-toolkit-javascript-sample) | indisponível | repositório inexistente ou privado |
| 47 | [zoom/videosdk-zoom-ui-toolkit-react-sample](https://github.com/zoom/videosdk-zoom-ui-toolkit-react-sample) | indisponível | repositório inexistente ou privado |
| 48 | [zoom/videosdk-zoom-ui-toolkit-vuejs-sample](https://github.com/zoom/videosdk-zoom-ui-toolkit-vuejs-sample) | indisponível | repositório inexistente ou privado |
| 49 | [zoom/videosdk-zoom-ui-toolkit-web](https://github.com/zoom/videosdk-zoom-ui-toolkit-web) | indisponível | repositório inexistente ou privado |
| 50 | [zoom/zoomapps-texteditor-vuejs](https://github.com/zoom/zoomapps-texteditor-vuejs) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### abseil/abseil-cpp — descartar

- Código: 1618 arquivos, 39 KB; linguagens: h 377 arq., cc 237 arq., sh 14 arq., py 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Oferece utilitários de ponteiros inteligentes que apenas envolvem a STL (WrapUnique, make_unique_for_overwrite) — `absl/memory/memory.h` · `WrapUnique`
✓ Implementa contêineres hash próprios em C++ (flat_hash_map/set sobre tabela open addressing) — `absl/container/internal/raw_hash_set.h` · `raw_hash_set`
✓ Implementa CRC32C com caminhos SIMD x86/ARM combinados e fallback — `absl/crc/internal/crc32_x86_arm_combined_simd.h` · `crc32c`
✓ Infraestrutura de debugging C++ com demangling, inclusive de símbolos Rust em stack traces — `absl/debugging/internal/demangle_rust.cc` · `demangle_rust`
✓ Primitivas de sincronização de baixo nível (Spinlock, spinlock_wait) com variantes por SO — `absl/base/internal/spinlock.h` · `SpinLock`
✓ Scripts de CI que rodam testes Bazel em Docker com sanitizers ASan/UBSan — `ci/linux_clang-latest_libcxx_asan_bazel.sh` · `UBSAN_CHECKS`
✓ Script de geração de podspec Apple a partir dos BUILD.bazel via bazel query — `absl/abseil.podspec.gen.py` · `collect_rules`
✓ Script de release LTS que reescreve versão/namspacing via substituição de strings — `create_lts.py` · `ReplaceStringsInFile`

### scipy/scipy — descartar

- Código: 2967 arquivos, 149 KB; linguagens: py 565 arq., c 278 arq., h 165 arq., cpp 39 arq., hpp 33 arq.; licença detectada: LICENSE.txt: Copyright (c) 2001-2002 Enthought, Inc. 2003, SciPy Developers. All rights reserved. (modelo: BSD (LICENSE.txt: Copyright (c) 2001-2002 Enthought, Inc. 2003, SciPy Developers; código de terceiros com licenças próprias em LICENSES/))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa o método de otimização sem derivadas COBYQA com região de confiança, exposto via função minimize — `subprojects/cobyqa/cobyqa/main.py` · `minimize`
✓ Rotinas de memória em C do solver SuperLU (alocação e liberação com contagem para debug) — `scipy/sparse/linalg/_dsolve/SuperLU/SRC/memory.c` · `superlu_malloc`
✓ Namespace principal do pacote expõe apenas versionamento, teste e LowLevelCallable, com submódulos carregados sob demanda — `scipy/__init__.py` · `LowLevelCallable`
✓ Comandos de build/teste do projeto com Meson via spin, com opções de ASan, OpenBLAS e Accelerate — `.spin/cmds.py` · `build`
✓ Configuração de pytest com marcadores, backends Array API (numpy, torch, cupy, jax) e suporte a WASM — `scipy/conftest.py` · `pytest_configure`
✓ Hooks de inicialização para distribuidores personalizarem o pacote — `scipy/_distributor_init.py` · `_distributor_init_local`
✓ Processamento de resultados de benchmarks de otimização em DataFrame com nfev, taxa de sucesso e tempo médio — `benchmarks/process_global_benchmarks.py` · `process_global_benchmarks`

### seanmonstar/try-lock — descartar

- Código: 6 arquivos, 8 KB; linguagens: rs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É um primitivo de concorrência genérico já coberto pela std (e std::sync só bloqueante) e sem conexão com o plano; usar AtomicBool direto nos pontos raros que precisarem resolve.
- Já no plano: não

✓ Lock leve baseado em um AtomicBool que guarda um valor genérico com UnsafeCell — `src/lib.rs` · `TryLock`
✓ Tenta adquirir o lock com um único swap atômico e devolve None se já estiver travado — `src/lib.rs` · `try_lock`
✓ Versão unsafe que aceita orderings de memória explícitos, com pânico se fracos demais na variante segura — `src/lib.rs` · `try_lock_explicit`
✓ Guard Locked solta o lock no Drop com o ordering Release — `src/lib.rs` · `Locked`
✓ Debug do lock tenta adquirir e imprime '<locked>' se não conseguir — `src/lib.rs` · `LockedPlaceholder`
✓ Só try-lock, sem espera/bloqueio como Mutex; no_std fora de testes — `src/lib.rs` · `into_inner`

### sendbird/sendbird-uikit-react-native — descartar

- Código: 953 arquivos, 22 KB; linguagens: tsx 366 arq., ts 163 arq., js 9 arq., sh 4 arq., kt 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (apenas LICENSE em subpacotes); uso não seguro sem verificação)
- Serve ao zylos: nada
- Já no plano: não

✓ Monorepo de UI kit de chat com pacotes de hooks, fundação visual e componentes, todos amarrados ao SDK do Sendbird — `packages/uikit-chat-hooks/src/index.ts` · `useGroupChannelMessages`
✓ Hooks de chat são redutores de estado de mensagens/canais, não orquestração de agentes — `packages/uikit-chat-hooks/src/channel/useChannelMessagesReducer.ts` · `useChannelMessagesReducer`
✓ Fundação é apenas biblioteca de componentes e temas (Box, Toast, Palette etc.) — `packages/uikit-react-native-foundation/src/index.ts` · `createTheme`
✓ Container raiz configura contexto do SDK Sendbird, conexão e serviços de plataforma nativos — `packages/uikit-react-native/src/index.ts` · `SendbirdUIKitContainer`
✓ Serviços de plataforma são wrappers de arquivo/clipboard/mídia nativos e Expo, sem relação com execução de código — `packages/uikit-react-native/src/index.ts` · `createNativeFileService`
✓ Utilitários genéricos são helpers triviais de hooks e arrays, sem mecanismo reaproveitável para o zylos — `packages/uikit-utils/src/hooks/index.ts` · `useDebounceEffect`
✓ Pasta docs-validation valida exemplos da documentação do produto, não lógica de agentes — `docs-validation/3_core-components/SendbirdUIKitContainer.tsx` · `SendbirdUIKitContainer`
✓ Testes cobrem hooks de chat com mocks do SDK (createMockSendbirdSDK), não mecanismos de governança ou sandbox — `packages/uikit-testing-tools/src/index.ts` · `createMockSendbirdSDK`

### sergiobenitez/version_check — descartar

- Código: 113 arquivos, 42 KB; linguagens: rs 4 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE presentes))
- Serve ao zylos: nada
- Já no plano: não

✓ Detecta a versão do rustc executando `rustc --verbose --version` e parseando a saída — `src/lib.rs` · `get_version_and_date`
✓ Expõe a tripla (versão, canal, data) do compilador instalado — `src/lib.rs` · `triple`
✓ Classifica o canal de release (dev/nightly/beta/stable) a partir da string de versão — `src/channel.rs` · `Channel::parse`
✓ Data de release codificada em bits (ano/mês/dia) com comparações — `src/date.rs` · `Date::from_ymd`
✓ Verifica se o compilador suporta feature flags (nightly/dev) — `src/lib.rs` · `is_feature_flaggable`
✗ Comparações de versão mínima/máxima/exata em forma semântica empacotada em u64 — `src/version.rs` · `Version::at_least`

### servo/rust-fnv — descartar

- Código: 8 arquivos, 21 KB; linguagens: rs 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (arquivos LICENSE-APACHE e LICENSE-MIT na raiz))
- Serve ao zylos: nada — no máximo seria dependência externa trivial; nada do código ensina mecanismo novo ao zylos.
- Já no plano: não

✓ Implementa FNV-1a como Hasher com estado inicial e primo constantes — `lib.rs` · `FnvHasher`
✓ Expõe type aliases de HashMap/HashSet com FNV como hasher padrão — `lib.rs` · `FnvHashMap`
✓ Oferece versão const fn do hash para uso em contexto de compilação — `lib.rs` · `fnv_hash`
✓ Funciona sem std (no_std) usando core e alloc condicionais — `lib.rs` · `FnvBuildHasher`
✓ Tem suíte de testes com vetores conhecidos do FNV-1a — `lib.rs` · `fnv1a`
✓ Permite semear o hasher com uma chave inicial — `lib.rs` · `with_key`
✗ CI própria de build/teste do crate — `.github/workflows/rust.yml` · `rust.yml`

### shepmaster/twox-hash — descartar

- Código: 56 arquivos, 95 KB; linguagens: rs 20 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Crate com features por algoritmo (xxhash32, xxhash64, xxhash3_64, xxhash3_128) e reexports de tipos Hasher — `src/lib.rs` · `XxHash3_64`
✓ Implementação própria do XXH3 com secret, seed e variantes oneshot/streaming — `src/xxhash3.rs` · `derive_secret`
✓ Testes de propriedade com proptest comparando implementação Rust contra binding C — `comparison/src/lib.rs` · `oneshot_same_as_many_chunks_impl`
✓ Binding FFI manual à biblioteca C xxHash com funções extern como XXH32_update — `xx_hash-sys/src/lib.rs` · `XxHash32`
✓ CLI utilitária de soma de hash de arquivos com pipeline dupla de threads leitor/hasheador — `twox-hash-sum/src/main.rs` · `hash_one_file`
✓ Ferramenta de comparação de desempenho Rust vs C com modos oneshot/chunked — `asmasm/src/main.rs` · `rust_chunked`
✓ Harness de benchmarking que roda cargo criterion por commit de git e limpa JSON bruto — `comparison/harness/src/main.rs` · `capture_hash`

### shinpr/claude-code-workflows — descartar

- Código: 316 arquivos, 12 KB; linguagens: mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de código: o sync-plugins.mjs é utilitário de empacotamento específico do ecossistema de plugins do Claude Code, e os agentes/skills são apenas texto de prompt, não mecanismo. No máximo serve como referência de conteúdo ao redigir skills do item 37.12, o que não justifica garimpo.
- Já no plano: não

✓ Script Node que gera plugins a partir de marketplace.json, copiando agentes e skills declarados para o diretório do plugin — `scripts/sync-plugins.mjs` · `generatePlugin`
✓ Valida caminhos de origem contra escape da raiz do repositório e recusa fontes que sejam symlinks — `scripts/sync-plugins.mjs` · `resolveSafeSource`
✓ Reescreve namespaces (de 'from:' para 'to:') em arquivos Markdown dos plugins, ordenando regras por tamanho para evitar colisão de prefixo — `scripts/sync-plugins.mjs` · `applyNamespaceRewrites`
✓ Valida que referências a subagentes locais em receitas usam o namespace correto do plugin, via regex sobre SKILL.md — `scripts/sync-plugins.mjs` · `validateLocalAgentNamespaces`
✓ Injeta avisos de deprecação no frontmatter (campo description) de skills/agents alvo — `scripts/sync-plugins.mjs` · `injectDeprecationNotice`
✓ Detecta desvio entre o conteúdo gerado e o real, comparando árvores de arquivos byte a byte em diretório temporário — `scripts/sync-plugins.mjs` · `checkDrift`
✓ Só aceita overrides com chaves permitidas (deprecations, namespace_rewrites) e rejeita chaves desconhecidas — `scripts/sync-plugins.mjs` · `mergeOverrides`
✗ Restante do repositório é documentação de prompts/skills em Markdown, sem lógica executável — `agents/task-executor.md` · `n/a`

### simao-coutinho/claude-usage-statusline — descartar

- Código: 9 arquivos, 3 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Lê do stdin JSON com percentuais usados de limites de taxa de 5 horas e 7 dias e da janela de contexto — `statusline.sh` · `five_pct`
✓ Mantém cache em /tmp com o último valor alto conhecido, só aceitando valor menor quando o timer de reset expira — `statusline.sh` · `cached_five_pct`
✓ Função converte epoch de reset em contagem regressiva formatada (dias/horas/minutos) — `statusline.sh` · `time_until`
✓ Extrai os campos do JSON de entrada com jq usando fallback para vazio — `statusline.sh` · `five_resets`
✓ Escreve de volta o cache com percentuais e resets após cada execução — `statusline.sh` · `CACHE_FILE`
✓ Formata os segmentos da linha de status concatenando rótulos 5h/7d/ctx com separadores — `statusline.sh` · `limits`
✗ Empacotado como plugin do Claude Code com manifestos de marketplace e hooks de setup — `.claude-plugin/plugin.json` · `plugin.json`

### sirmalloc/ccstatusline — descartar

- Código: 525 arquivos, 92 KB; linguagens: ts 228 arq., tsx 40 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI principal lê stdin, analisa o transcript JSONL do Claude Code e renderiza linhas de status com widgets e powerline — `src/ccstatusline.ts` · `renderMultipleLines`
✓ Catálogo de ~100 widgets de UI (tokens, cache, git, custo de sessão, timers) exportados como componentes de status line — `src/widgets/index.ts` · `ContextBarWidget`
✓ TUI interativa completa em Ink/React com menus de instalação, cores, powerline e import/export de configuração — `src/tui/App.tsx` · `AppScreen`
✓ Lê e escreve o settings.json do Claude Code para instalar/desinstalar o comando de status line — `src/types/ClaudeSettings.ts` · `ClaudeSettings`
✓ Trata payloads de hooks do Claude Code (PreToolUse, UserPromptSubmit) apenas para atualizar a linha de status — `src/ccstatusline.ts` · `isDispatchableHookPayload`
✓ Métricas derivadas do transcript JSONL do Claude Code (tokens, velocidade, compactação, skills) — `src/utils/jsonl.ts` · `getTranscriptAnalysis`
✓ Sanitização de texto ANSI antes de imprimir no terminal — `src/ccstatusline.ts` · `sanitizeTerminalText`

### skrub-data/skrub — descartar

- Código: 448 arquivos, 75 KB; linguagens: py 83 arq., js 14 arq., sh 3 arq.; licença detectada: BSD (modelo: BSD)
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca de ML tabular: exporta transformadores como TableVectorizer, GapEncoder, StringEncoder e fuzzy_join para dataframes pandas/polars — `skrub/__init__.py` · `TableVectorizer`
✓ Agrega tabela auxiliar antes de fazer join com a tabela principal (join com agregação one-to-many) — `skrub/_agg_joiner.py` · `AggJoiner`
✓ Meta-transformador que aplica um transformador a colunas selecionadas, clonando-o por coluna com joblib em paralelo — `skrub/_apply_to_each_col.py` · `ApplyToEachCol`
✓ Framework DataOps: pipelines lazy com escolhas de hiperparâmetros e busca via Optuna — `skrub/_data_ops/_data_ops.py` · `DataOp`
✓ Gera stub .pyi para atributos criados dinamicamente, com CI que verifica diff do stub — `build_tools/generate_data_ops_stub.py` · `DataOp`
✓ Relatório HTML interativo de dataframe com templates e JS (filtros, sumários de colunas) — `skrub/_reporting/__init__.py` · `TableReport`
✓ Base comum dos estimadores que apenas define o template de link de documentação do sklearn — `skrub/_base.py` · `SkrubBaseEstimator`

### smol-rs/atomic-waker — descartar

- Código: 13 arquivos, 20 KB; linguagens: rs 2 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 OU MIT (LICENSE-APACHE e LICENSE-MIT na raiz))
- Serve ao zylos: Nada diretamente: é a mesma AtomicWaker já disponível via futures; se algum executor/event-loop interno do gateway ou do daemon precisar de wakeup lock-free, basta depender do crate publicado. Não há mecanismo novo a extrair.
- Já no plano: não

✓ Crate no_std que expõe uma primitiva de sincronização para despertar tarefas assíncronas, coordenando notificações concorrentes com um único AtomicUsize de estado — `src/lib.rs` · `AtomicWaker`
✓ Register troca o waker por CAS de WAITING para REGISTERING, evitando clonar se old_waker.will_wake — `src/lib.rs` · `register`
✓ Suporta alvos sem atomics via feature opcional com polyfill do portable-atomic — `src/lib.rs` · `portable-atomic`
✓ Documenta e trata a corrida entre register e wake por meio dos bits REGISTERING e WAKING (constantes de estado) — `src/lib.rs` · `WAKING`
✓ Fornece wake e take para consumir o waker registrado — `src/lib.rs` · `take`
✓ Benchmarks Criterion medem register/wake/take em contenção baixa (iteração serial) e alta (rayon em paralelo) — `benches/waker.rs` · `store_and_wake`
✓ Testes básicos cobrem o comportamento da primitiva — `tests/basic.rs` · `basic`
✗ Licença dupla com arquivos de licença presentes na raiz — `LICENSE-APACHE` · `LICENSE-APACHE`

### smol-rs/fastrand — descartar

- Código: 14 arquivos, 31 KB; linguagens: rs 3 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença MIT OR Apache-2.0 (LICENSE-APACHE e LICENSE-MIT na árvore))
- Serve ao zylos: Nada diretamente; no máximo seria dependência passiva para sementes de teste, IDs provisórios ou jitter, coisa que o plano já resolve com dependências comuns sem precisar deste repositório como referência.
- Já no plano: não

✓ Implementa o gerador WyRand com constantes do wyhash, sem segurança criptográfica — `src/lib.rs` · `gen_u64`
✓ Geração sem viés por módulo usando multiplicação alta (método de Lemire) — `src/lib.rs` · `gen_mod_u64`
✓ Deriva um gerador 'spinoff' determinístico a partir do estado atual — `src/lib.rs` · `fork`
✓ RNG global por thread-local com restauração do estado mesmo em pânico — `src/global_rng.rs` · `RestoreOnDrop`
✓ Semente do gerador global via hash de Instant e id da thread (fallback, não crypto) — `src/global_rng.rs` · `random_seed`
✓ Funções livres de conveniência (bool, shuffle, choice, choose_multiple) sobre o gerador thread-local — `src/global_rng.rs` · `choose_multiple`
✓ Benchmark comparando com wyhash direto via crate rand — `benches/bench.rs` · `shuffle_fastrand`

### spire-rs/countio — descartar

- Código: 24 arquivos, 43 KB; linguagens: rs 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Wrapper Counter<D> que soma bytes lidos/escritos em qualquer Read/Write/Seek, com métodos reader_bytes, writer_bytes e total_bytes — `src/counter/mod.rs` · `Counter`
✓ Implementa Read/BufRead/Write/Seek contando bytes ao delegar ao objeto interno — `src/counter/stdlib.rs` · `Read`
✓ Implementa AsyncRead/AsyncWrite/AsyncBufRead/AsyncSeek do tokio contando bytes lidos via ReadBuf — `src/counter/tokio.rs` · `poll_read`
✓ Implementa os mesmos traits assíncronos para o ecossistema futures (futures_io) — `src/counter/futures.rs` · `poll_write`
✓ Progress<D> estende Counter com totais esperados e porcentagens reader_percentage/writer_percentage — `src/progress/mod.rs` · `Progress`
✓ Prelude reexporta apenas Counter e Progress; crate com #![forbid(unsafe_code)] — `src/lib.rs` · `prelude`
✓ Exemplos de uso são apenas um contador e uma barra de progresso de I/O — `examples/counter.rs` · `Counter`

### srijs/rust-crc32fast — descartar

- Código: 22 arquivos, 109 KB; linguagens: rs 10 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE presentes, apesar do resumo indicar ausência de licença))
- Serve ao zylos: nada
- Já no plano: não

✓ Calcula CRC32 IEEE com detecção de recursos de CPU em tempo de execução para escolher a implementação ótima — `src/lib.rs` · `Hasher`
✓ Implementação baseline de software com slicing-by-16 usando tabelas de 16 entradas — `src/baseline.rs` · `update_fast_16`
✓ Backend x86 SIMD com PCLMULQDQ e variantes AVX2/AVX-512 com VPCLMULQDQ, com cache de detecção atômica — `src/specialized/pclmulqdq.rs` · `calculate_avx512`
✓ Backend aarch64 usando instruções crc32 e kernel PMULL com múltiplos fluxos — `src/specialized/aarch64.rs` · `calculate_pmull`
✓ Permite combinar estados de CRC de blocos parciais (crc de a\|\|b a partir de crc(a), crc(b) e comprimento) — `src/combine.rs` · `combine`
✓ Seleção dos backends SIMD por cfg de arquitetura, com enum State vazio quando não há suporte — `src/specialized/mod.rs` · `State`
✓ build.rs detecta a versão do rustc para habilitar intrinsics estáveis (ARM CRC32 em 1.80, VPCLMULQDQ em 1.89) mantendo o MSRV — `build.rs` · `minor_rustc_version`

### storyyeller/stable_deref_trait — descartar

- Código: 6 arquivos, 9 KB; linguagens: rs 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (LICENSE-APACHE e LICENSE-MIT presentes, sem arquivo LICENSE unificado))
- Serve ao zylos: nada
- Já no plano: não

✓ Define um unsafe marker trait para tipos cujo deref aponta para endereço fixo mesmo após move — `src/lib.rs` · `StableDeref`
✓ Define variante para tipos cujos clones deref para o mesmo endereço (Rc, Arc) — `src/lib.rs` · `CloneStableDeref`
✓ Implementa o trait para Box, Vec, String, Cow, Rc e Arc via cfg de features alloc/std — `src/lib.rs` · `Box`
✓ Implementa o trait para guardas de sincronização do std — `src/lib.rs` · `MutexGuard`
✓ Implementa o trait para Ref/RefMut e referências &T e &mut T — `src/lib.rs` · `RefMut`
✓ Suporta no_std ao desativar a feature padrão std — `src/lib.rs` · `no_std`
✓ Documentado como dependência para crates como owning_ref e rental, não para agentes — `src/lib.rs` · `owning_ref`

### suscom-lab/zeromerge — descartar

- Código: 70 arquivos, 87 KB; linguagens: py 11 arq., sh 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa compressão do KV cache via monkey-patch dos forwards de atenção de Llama, Mistral, Falcon e Qwen2 no transformers — `mergekv/mergekv.py` · `AttForwardArgs`
✓ Faz fusão/seleção de tokens do cache por score de atenção com top-k e cauda preservada em ordem original — `mergekv/mergekv.py` · `topk_split_new`
✓ Atenção customizada com janela, pool e fator de encolhimento dos scores — `mergekv/mergekv.py` · `score_scaled_dot_product_attention`
✓ Avaliação em InfiniteBench com retomada por IDs já processados — `exam/exam_infiniteBench.py` · `load_existing_ids`
✓ Benchmark de throughput/latência com orçamento de cache proporcional ao prompt — `exam/exam_throughput.py` · `benchmark_kv_cache`
✓ Avaliação ROUGE no xsum com configuração do MergeKV — `exam/exam_rouge.py` · `data_infer`
✓ Coleta e salvamento de estados de saída por camada em arquivos .pt — `exam/exam_wikitext_generate_mergekv.py` · `save_out_states`
✓ Bancada de hiperparâmetros via shell script — `scripts/e_ablation_rouge.sh` · `run_experiment`

### tailwindlabs/tailwindcss — descartar

- Código: 569 arquivos, 43 KB; linguagens: ts 177 arq., rs 57 arq., mjs 10 arq., tsx 6 arq., js 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Derive proc-macro que gera uma tabela de 256 entradas para classificar bytes, usada pelo extrator de candidatos — `crates/classification-macros/src/lib.rs` · `classify_bytes_derive`
✓ Scanner em Rust que varre arquivos e extrai classes candidatas, exposto ao Node via napi — `crates/node/src/lib.rs` · `Scanner`
✓ Máquinas de estado por tipo de token (variante, utilitária, string) para extrair candidatos de código-fonte — `crates/oxide/src/extractor/mod.rs` · `Extractor`
✓ Iterador paralelo de diretórios com suporte a gitignore (crate vendada do BurntSushi/ignore) — `crates/ignore/src/lib.rs` · `WalkBuilder`
✓ Build no navegador com rebuild incremental via MutationObserver observando class do DOM — `packages/@tailwindcss-browser/src/index.ts` · `createCompiler`
✓ CLI de build com parser de argumentos próprio — `packages/@tailwindcss-cli/src/index.ts` · `run`
✗ Scanner com detecção automática de fontes e respeitar ignore/extendências de template — `crates/oxide/src/scanner/auto_source_detection.rs` · `Scanner`

### teddriggs/ident_case — descartar

- Código: 7 arquivos, 6 KB; linguagens: rs 1 arq.; licença detectada: MIT (modelo: MIT (dupla Apache-2.0/MIT))
- Serve ao zylos: nada
- Já no plano: não

✓ Enum RenameRule define regras de conversão (None, LowerCase, PascalCase, CamelCase, SnakeCase, ScreamingSnakeCase, KebabCase) para identificadores Rust — `src/lib.rs` · `RenameRule`
✓ Método que aplica regra de caixa a nomes de variantes de enum, com conversão para snake_case caractere a caractere — `src/lib.rs` · `apply_to_variant`
✓ Método que aplica regra de caixa a nomes de campos, tratando sublinhados e capitalização — `src/lib.rs` · `apply_to_field`
✓ Conversão de string para a regra via FromStr, aceitando 'snake_case', 'camelCase' etc. — `src/lib.rs` · `from_str`
✓ Testes que verificam cada regra contra tabela de pares original/convertido, incluindo sublinhados à esquerda e duplos — `src/lib.rs` · `rename_fields`
✗ Crate de um único arquivo (6.3 KB), herdado do código do Serde, com licença dupla Apache/MIT — `Cargo.toml` · `LICENSE`

### tml-epfl/icl-alignment — descartar

- Código: 62 arquivos, 113 KB; linguagens: sh 10 arq., py 8 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é tooling de avaliação acadêmica de prompting em Python, sem mecanismos de agente, ferramentas ou gateway. No máximo serviria como inspiração trivial para o conjunto de avaliação do F22.6, mas isso o plano já cobre.
- Já no plano: não

✓ Script de inferência CLI que roda avaliação (alpaca_eval, mt-bench, just_eval) com motores vLLM, HF e OpenAI — `src/unified_infer.py` · `parse_args`
✓ Fábrica de templates de conversa por modelo (llama-2, mistral, zephyr, gemma, vicuna etc.) com estilos de separador — `src/fastchat_conversation.py` · `get_conv_template`
✓ Formatador de prompt URIAL que injeta exemplos few-shot como mensagem de sistema — `src/unified_utils.py` · `apply_template`
✓ Gerenciador de modelos HF com quantização (bf16, int8, bnb4, GPTQ) e carregamento via AutoModelForCausalLM — `src/hf_models.py` · `DecoderOnlyModelManager`
✓ Critério de parada customizado por strings de fim de função na geração — `src/hf_models.py` · `EndOfFunctionCriteria`
✓ Logits processor que enviesa tokens alvo só quando não aparecem nos últimos k tokens — `src/hf_models.py` · `BiasWordsLogitsProcessor`
✓ Persistência dos resultados de avaliação em JSON com metadados por benchmark — `src/unified_utils.py` · `save_outputs`
✓ Scripts de execução para benchmarks de chat (alpaca_eval e mt-bench) por modelo — `run_scripts/mt-bench/llama3-8b-urial.sh` · `urial`

### tokio-rs/bytes — descartar

- Código: 47 arquivos, 206 KB; linguagens: rs 22 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: zylos não precisa reimplementar buffers; se algum crate precisar de Bytes, seria apenas dependência padrão do ecossistema Rust, não um garimpo de funcionalidade.
- Já no plano: não

✓ Define a trait de leitura de buffer com métodos como remaining, chunk e advance, com leitura de inteiros little/big-endian — `src/buf/buf_impl.rs` · `Buf`
✓ Implementa container de bytes clonável com compartilhamento zero-copy via vtable e contagem de referência — `src/bytes.rs` · `Bytes`
✓ Implementa buffer mutável único com ponteiros marcados (KIND_ARC/KIND_VEC), freeze para virar Bytes e split_off O(1) — `src/bytes_mut.rs` · `BytesMut`
✓ Exporta as traits fundamentais Buf e BufMut e adaptadores Chain, Take, Limit, Reader, Writer — `src/buf/mod.rs` · `BufMut`
✓ Suporte opcional de serialização de Bytes/BytesMut como bytes via serde — `src/serde.rs` · `serde_impl`
✓ Permite construir Bytes zero-copy de memória mapeada com dono de tempo de vida próprio — `src/bytes.rs` · `from_owner`
✓ Crate no_std com abort próprio e erro TryGetError para leituras insuficientes — `src/lib.rs` · `TryGetError`
✓ Alternância entre atomics do core e do loom para testes de concorrência sob a feature loom — `src/loom.rs` · `AtomicMut`

### tokio-rs/tracing — descartar

- Código: 348 arquivos, 90 KB; linguagens: rs 122 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de novo a garimpar: o zylos já usa tracing/tracing-appender (rastro do F14 e rotação de log do item 20.4). No máximo serve como referência de padrões de teste e filtro por camada, não como código a assimilar.
- Já no plano: 20.4, 14.6, 23.9

✓ Escritor de log não bloqueante com thread dedicada e guarda de flush em encerramento abrupto do processo — `tracing-appender/src/lib.rs` · `non_blocking`
✓ Appender de arquivo com rotação por minuto/hora/dia e opção de nunca rotacionar — `tracing-appender/src/lib.rs` · `RollingFileAppender`
✓ Macro atributo que cria e entra em um span a cada chamada da função, com skip de argumentos e campos extras — `tracing-attributes/src/lib.rs` · `instrument`
✓ Primitivas centrais: Subscriber, Event, Span, Metadata, Field e Dispatch em crate no_std opcional — `tracing-core/src/lib.rs` · `Subscriber`
✓ Camada que captura o contexto atual de spans e permite anexá-lo a erros para exibição posterior — `tracing-error/src/lib.rs` · `SpanTrace`
✓ Camada que grava abertura/fechamento de spans como amostras dobradas para flamegraph via inferno — `tracing-flame/src/lib.rs` · `FlameLayer`
✓ Trait de extensão que anexa um span a futures/streams, entrando no span a cada poll e no Drop — `tracing-futures/src/lib.rs` · `Instrument`
✓ Filtros por diretiva de ambiente, alvo e nível com cache de interesses por camada — `tracing-subscriber/src/filter/env/mod.rs` · `EnvFilter`

### trailofbits/test-fuzz — descartar

- Código: 128 arquivos, 112 KB; linguagens: rs 31 arq., sh 4 arq.; licença detectada: AGPL (modelo: AGPL-3.0)
- Serve ao zylos: Nada como dependência (AGPL e o F26.2 já planeja cargo fuzz para parser de argumentos, egress e deep links). Como referência de prática, o padrão de corpus/crashes/replay e a geração automática de valores de borda poderiam inspirar os alvos de fuzzing do F26.2.
- Já no plano: F26.2 (fuzzing com cargo fuzz); tangencialmente 26.3 (proptest)

✓ Macro attribute que instrumenta funções para fuzzing, gravando os argumentos em corpus via Serde — `macro/src/lib.rs` · `test_fuzz`
✓ Subcomando cargo que orquestra build, replay, consolidação de corpus e cobertura dos alvos de fuzzing — `cargo-test-fuzz/src/lib.rs` · `run`
✓ Struct de configuração com opções de corpus, crashes, hangs, replay e cobertura — `cargo-test-fuzz/src/lib.rs` · `TestFuzz`
✓ Runtime grava argumentos serializados nomeados por SHA-1 do conteúdo no diretório do corpus — `runtime/src/lib.rs` · `write_args`
✓ Geração automática de valores de borda (min/max/default) para tipos dos alvos — `runtime/src/lib.rs` · `auto`
✓ Combinators Serde para serializar referências, Mutex, RwLock e ref mut como valores possuídos — `serde_combinators/src/lib.rs` · `SerializeWith`
✓ Layout de diretórios determinístico de corpus/crashes/hangs por crate e target — `internal/src/dirs.rs` · `corpus_directory_from_target`
✓ Modo replay que reexecuta crashes e hangs gravados — `cargo-test-fuzz/src/lib.rs` · `Object`

### unicode-rs/unicode-segmentation — descartar

- Código: 34 arquivos, 406 KB; linguagens: rs 10 arq., py 2 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 OU MIT (LICENSE-APACHE e LICENSE-MIT presentes; sem arquivo LICENSE único))
- Serve ao zylos: Como dependência direta (cargo add unicode-segmentation) para tokenização/fatiamento de texto correto em português e outras línguas no RAG/memória e no processamento de resultados de ferramentas — não como código a copiar.
- Já no plano: não

✓ Implementa iteração por grapheme clusters, palavras e frases conforme UAX#29 via trait — `src/lib.rs` · `UnicodeSegmentation`
✓ Cursor de segmentação de graphemes que funciona com strings não contíguas (ropes), pedindo contexto ao chamador — `src/grapheme.rs` · `GraphemeCursor`
✓ Enum de resultado indicando que falta PreContext, PrevChunk ou NextChunk para resolver uma fronteira — `src/grapheme.rs` · `GraphemeIncomplete`
✓ Máquina de estados de quebra de sentença com regras SB1 a SB11 — `src/sentence.rs` · `SentenceBreaksState`
✓ Máquina de estados de word boundaries com regras WB3c/WB4 e tratamento de emoji/ZWJ — `src/word.rs` · `UWordBoundsState`
✓ Tabelas Unicode geradas por script, na versão 18.0.0 — `src/tables.rs` · `UNICODE_VERSION`
✓ Benchmarks Criterion comparando graphemes com chars do stdlib — `benches/chars.rs` · `grapheme`

### unicode-rs/unicode-width — descartar

- Código: 21 arquivos, 127 KB; linguagens: rs 10 arq., py 1 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 OU MIT (LICENSE-APACHE e LICENSE-MIT presentes na raiz))
- Serve ao zylos: Serve apenas como dependência crata para renderização correta de texto (CLI, terminal do cockpit, truncamento de linhas em painéis), não como código a assimilar. O mecanismo de tabelas geradas e máquina de estados de largura é bem feito mas é um problema resolvido que não toca nenhuma fase do plano.
- Já no plano: não

✓ Calcula a largura de exibição de char e str conforme UAX #11, com trait UnicodeWidthStr e feature opcional 'cjk' que altera o tratamento de caracteres ambíguos — `src/lib.rs` · `UnicodeWidthStr`
✓ Lookup de largura por caractere em tabelas multinível geradas (root/middle/leaves com larguras empacotadas em 2 bits), com fast path ASCII e retorno None para controles — `src/lookup.rs` · `single_char_width`
✓ Trata sequências de emoji (ZWJ, modificadores, presentation sequences, regional indicators) e ligaduras script-específicas via máquina de estados de contexto — `src/lookup.rs` · `width_in_generic`
✓ Estrutura compacta WidthInfo empacotada em u16 com flags de bits para emoji/text presentation e ligaduras transparentes — `src/width_info.rs` · `WidthInfo`
✓ Consultas binárias sobre tabelas geradas para propriedades como Joining_Group=Lam, Emoji_Modifier_Base e sequências de apresentação — `src/gen/props.rs` · `is_emoji_modifier_base`
✓ Tabelas estáticas geradas automaticamente por script Python, com constante de versão Unicode (18.0.0) e alinhamentos de cache (Align32/64/128) — `src/gen/tables.rs` · `UNICODE_VERSION`
✓ Teste que verifica que a largura é invariante sob normalização Unicode (NFC/NFD/NFKC/NFKD) — `src/test.rs` · `test_normalization`
✓ Função auxiliar que distingue caracteres zero-width Joining_Type=Transparent usados pelas ligaduras Alef-Lamed — `src/props.rs` · `is_transparent_zero_width`

### uuid-rs/uuid — descartar

- Código: 72 arquivos, 129 KB; linguagens: rs 34 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 OU MIT (LICENSE-APACHE e LICENSE-MIT na raiz))
- Serve ao zylos: nada
- Já no plano: não

✓ Gera UUIDs de todas as versões padronizadas (v1 a v8) por features de Cargo — `src/lib.rs` · `Uuid::new_v4`
✓ Builder de baixo nível que constrói UUIDs de qualquer versão sem features adicionais — `src/builder.rs` · `Builder::from_random_bytes`
✓ Parser com diagnósticos detalhados de erro por caractere/grupo/length — `src/error.rs` · `InvalidUuid::into_err`
✓ Alvo de fuzzing com AFL que compara consistência entre todos os formatos de parse — `fuzz/parse/main.rs` · `de`
✓ Crate interno para configurar fonte de aleatoriedade em wasm32-unknown-unknown — `rng/src/lib.rs` · `__private`
✓ Implementações externas opcionais (serde, borsh, slog, arbitrary) atrás de features — `src/external.rs` · `serde_support`
✓ Contexto de timestamp monotônico para v1/v6/v7 — `src/lib.rs` · `ContextV7`
✗ Formatadores sem alocação (hyphenated, simple, urn, braced) escrevendo em buffer de bytes — `src/fmt.rs` · `Hyphenated::encode_lower`

### vercel/geist-font — descartar

- Código: 6090 arquivos, 39 KB; linguagens: py 5 arq.; licença detectada: LICENSE.txt: Copyright (c) 2023 Vercel, in collaboration with basement.studio  (modelo: Licenças de fonte: OFL.txt para as fontes; código do repositório com copyright 2023 Vercel / basement.studio (LICENSE.txt))
- Serve ao zylos: nada
- Já no plano: não

✓ Build da família Geist Serif a partir de fontmake/fontTools, com geração de estáticos e variável (eixo ELSH) — `scripts/build-geist-serif.py` · `finish_variable`
✓ Expansão própria de corner/cap components e strokes de Glyphs 3 em pontos reais, sem glyphsLib — `scripts/glyphs_corners.py` · `outline_stroke`
✓ Correção automática de contornos: remove picos de largura zero e inverte contornos com área/orientação errada — `scripts/build-geist-serif.py` · `tidy_contours`
✓ Recomposição de glifos que perderam composição após remoção de sobreposições, verificada por XOR de áreas — `scripts/build-geist-serif.py` · `recompose`
✓ Leitura de fontes .glyphspackage/.glyphs via openstep_plist, com índice por glyphname — `scripts/glyphs_corners.py` · `GlyphsSource`
✓ Script de inicialização de fork baseado no googlefonts-project-template: reescreve URLs do README e gera OFL.txt — `scripts/customize.py` · `repo_url`
✓ Parser YAML mínimo sem dependências para extrair nome de família e fontes de config-Geist.yaml — `scripts/read-config.py` · `parser`
✗ CI do Google Fonts: relatórios Fontspector e badges por categoria de checagem — `out/badges/FontspectorQA.json` · `overall`

### webdesus/fs_extra — descartar

- Código: 16 arquivos, 89 KB; linguagens: rs 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Copia arquivos com opções de sobrescrever/pular e buffer configurável — `src/file.rs` · `copy`
✓ Cópia de arquivo com callback de progresso reportando bytes copiados — `src/file.rs` · `copy_with_progress`
✓ Copia listas de diretórios e arquivos recursivamente — `src/lib.rs` · `copy_items`
✓ Cópia de itens com progresso agregado e decisão de sobrescrever/pular/abortar — `src/lib.rs` · `copy_items_with_progress`
✓ Define opções de cópia de diretório (overwrite, skip_exist, depth, copy_inside) — `src/dir.rs` · `CopyOptions`
✓ Enumera atributos de entrada de diretório (nome, tamanho, datas) para listagem detalhada — `src/dir.rs` · `DirEntryAttr`
✓ Tipos de erro próprios mapeando erros de I/O do sistema — `src/error.rs` · `ErrorKind`
✓ Move arquivo copiando e depois removendo a origem — `src/file.rs` · `move_file`

### wojtekmaj/react-pdf — descartar

- Código: 149 arquivos, 27 KB; linguagens: ts 30 arq., tsx 24 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Componente React que carrega PDFs via pdfjs-dist com cache de documentos e suporte a senha — `packages/react-pdf/src/Document.tsx` · `findDocumentSource`
✓ Exporta apenas componentes de visualização (Document, Outline, Page, Thumbnail) e hooks de contexto — `packages/react-pdf/src/index.ts` · `useDocumentContext`
✓ Serviço de links do pdf.js que resolve destinos e rola até páginas — `packages/react-pdf/src/LinkService.ts` · `goToDestination`
✓ Cache genérico de recursos (fonte e documento) com comparação de chaves — `packages/react-pdf/src/shared/ResourceCache.ts` · `ResourceCache`
✓ Testes de navegador com vitest + Playwright headless — `packages/react-pdf/vitest.config.ts` · `defineConfig`
✓ Hook de resolução de recursos com suspensão — `packages/react-pdf/src/shared/hooks/useResolver.ts` · `useResolver`
✓ Utilitários de detecção de navegador e conversão de data URI em bytes — `packages/react-pdf/src/shared/utils.ts` · `dataURItoByteString`
✓ Exemplos de uso com Next.js, Vite e webpack5, sem lógica além da renderização — `sample/vite/Sample.tsx` · `Sample`

### ykdojo/paper-search — descartar

- Código: 9 arquivos, 3 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — atende apenas busca pontual de papers no OpenAlex; o zylos já cobre integrações HTTP genéricas no F28 (28.7 http.requisitar, 28.8 OpenAPI), que cobririam isso sem código novo.
- Já no plano: F28 (28.7, 28.8) já cobre integração HTTP/OpenAPI; busca acadêmica em si não está no plano e não precisa estar

✓ Busca artigos acadêmicos na API OpenAlex via curl, com paginação e ordenação por relevância/citações/data — `scripts/search.sh` · `SORT_KEY`
✓ Obtém detalhes de um artigo por DOI ou ID OpenAlex, resolvendo e codificando o DOI com jq — `scripts/paper.sh` · `ENCODED`
✓ Reconstrói o resumo a partir do abstract_inverted_index do OpenAlex, ordenando palavras por posição — `scripts/paper.sh` · `abstract_inverted_index`
✓ Envia parâmetro mailto (polite pool) da API OpenAlex em ambas as consultas — `scripts/search.sh` · `MAILTO`
✓ Usa jq para formatar títulos, citações, autores, DOI e conceitos em texto plano — `scripts/search.sh` · `cited_by_count`
✓ Trata três formas de identificador: ID OpenAlex (W...), URL openalex.org e DOI/URL de DOI — `scripts/paper.sh` · `ID`
✗ É um plugin/skill para Claude (manifesto e SKILL.md), não uma biblioteca reutilizável — `skills/paper-search/SKILL.md` · `SKILL.md`

### zcz718/paperradar — descartar

- Código: 47 arquivos, 34 KB; linguagens: py 25 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Escrita atômica de JSON com temp-then-rename para evitar corrupção em execuções paralelas — `scripts/_atomic.py` · `atomic_write_json`
✓ Resolução de variáveis de ambiente lendo launchctl e arquivos rc do shell do usuário — `scripts/_env_resolve.py` · `load_env_from_user_shell`
✓ Cliente HTTP compartilhado com retry, back-off exponencial e tratamento de 429 para os adaptadores de fontes — `scripts/_http.py` · `fetch_json`
✓ Parser centralizado de identificadores de artigos (PMID, DOI, arXiv) com regexes tolerantes — `scripts/_id_parser.py` · `parse_paper_id`
✓ Esquema versionado do artefato fulltext.json com validação que falha ruidosamente na leitura — `scripts/_schemas.py` · `load_fulltext`
✓ Subsistema de pontuação de papers por relevância, recência, popularidade e qualidade com pesos configuráveis — `scripts/_scoring.py` · `calculate_relevance_score`
✓ Adaptadores de busca em múltiplas fontes acadêmicas (bioRxiv, Crossref, CORE, OpenAlex, PubMed) — `scripts/sources/search_openalex.py` · `collect_keyword_terms`

### zoom/videosdk-uitoolkit-android-sample — descartar

- Código: 46 arquivos, 38 KB; linguagens: kt 6 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Atividade de entrada/saída de sessão que monta ZoomVideoSDKSessionContext e chama joinSession do Zoom Video SDK — `app/src/main/java/us/zoom/uitoolkitsample/JoinActivity.kt` · `doJoin`
✓ Geração de JWT HS256 no dispositivo (HMAC-SHA256 via javax.crypto) para autenticar no Zoom, marcada como só para desenvolvimento — `app/src/main/java/us/zoom/uitoolkitsample/JwtTokenHelper.kt` · `generateZoomVideoSdkToken`
✓ Application que inicializa o ZoomVideoSDK e anexa o gerenciador de UI toolkit — `app/src/main/java/us/zoom/uitoolkitsample/UIToolKitApp.kt` · `ensureToolkitAttached`
✓ Activity principal que implementa ZoomVideoSDKDelegate e liga botões do toolkit (vídeo, áudio, compartilhar, sair) à sessão — `app/src/main/java/us/zoom/uitoolkitsample/MainActivity.kt` · `ZoomVideoSDKDelegate`
✓ Carrossel de introdução com ViewPager2 que só navega para a tela de criar/entrar em sessão — `app/src/main/java/us/zoom/uitoolkitsample/LaunchActivity.kt` · `LaunchPagerAdapter`
✗ O toolkit de UI em si é um binário fechado (zmuitoolkit.aar), não há código fonte dele no repositório — `zmuitoolkit/build.gradle` · `ZMUIToolKitManager`

### zoom/videosdk-web-sample — descartar

- Código: 339 arquivos, 23 KB; linguagens: ts 80 arq., tsx 70 arq., js 2 arq.; licença detectada: LICENSE.md: Use of this sample app is subject to our [Terms of Use](https://explore.zoom.us/en/video-sdk-terms/) (modelo: LICENSE.md sujeita aos Zoom Video SDK Terms of Use (não é licença open source padrão))
- Serve ao zylos: nada
- Já no plano: não

✓ Cria o cliente do Zoom Video SDK e faz join de sessão com signature/sdkKey, gerenciando estados de conexão (reconnecting, failover, closed) — `src/App.tsx` · `onConnectionChange`
✓ Redutor de estado de mídia que liga/desliga encode/decode de áudio, vídeo e compartilhamento de tela — `src/App.tsx` · `mediaReducer`
✓ Gera token de vídeo no próprio cliente a partir de sdkSecret passado por query string e renderiza a raiz React com o ZoomContext — `src/index.tsx` · `generateVideoToken`
✓ View alternativa de espectador de streaming usando o submódulo broadcast-streaming do SDK — `src/streaming-viewer/index.tsx` · `ZoomStreaming.createClient`
✓ Pacote de hooks utilitários genéricos de UI (debounce, drag, resize, unmount) — `src/hooks/index.ts` · `useDebounceFn`
✓ Mapa de ícones SVG de anotação/whiteboard exportados como componentes React — `src/component/svgs/annotation/index.ts` · `IconMap`
✓ Ícone animado de nível de volume de áudio com 9 estágios de SVG — `src/component/svgs/audio/index.tsx` · `AudoiAnimationIcon`

### ryansingman/arxiv2md — indisponível

repositório inexistente ou privado

### shilin/aether — indisponível

repositório inexistente ou privado

### srd/aether — indisponível

repositório inexistente ou privado

### starbuck245/saas-founder-corpus — indisponível

repositório inexistente ou privado

### tuda-hwai/compresskv — indisponível

clone falhou: fatal: unable to access 'https://github.com/tuda-hwai/compresskv.git/': The requested URL returned error: 403

### webui/open-webui — indisponível

repositório inexistente ou privado

### ymungerdev/claude-website-design-stack — indisponível

repositório inexistente ou privado

### zhuxiangyi/slopstop — indisponível

repositório inexistente ou privado

### zoom/scribe-quickstart — indisponível

repositório inexistente ou privado

### zoom/videosdk-windows-dotnet-quickstart — indisponível

repositório inexistente ou privado

### zoom/videosdk-zoom-ui-toolkit-angular-sample — indisponível

repositório inexistente ou privado

### zoom/videosdk-zoom-ui-toolkit-ios — indisponível

repositório inexistente ou privado

### zoom/videosdk-zoom-ui-toolkit-javascript-sample — indisponível

repositório inexistente ou privado

### zoom/videosdk-zoom-ui-toolkit-react-sample — indisponível

repositório inexistente ou privado

### zoom/videosdk-zoom-ui-toolkit-vuejs-sample — indisponível

repositório inexistente ou privado

### zoom/videosdk-zoom-ui-toolkit-web — indisponível

repositório inexistente ou privado

### zoom/zoomapps-texteditor-vuejs — indisponível

repositório inexistente ou privado
