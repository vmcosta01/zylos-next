# Catálogo — lote 074

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 2 · descartar 46 · indisponível 2 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [retep998/winapi-rs](https://github.com/retep998/winapi-rs) | garimpar | É um crate maduro de bindings FFI (declarações, não lógica): útil só como referência de APIs do Windows para o sandbox nativo, não como código a assimilar. |
| 2 | [yaahc/displaydoc](https://github.com/yaahc/displaydoc) | garimpar | Crate de proc-macro real e pequeno (derive Display via doc comment) que serve só como dependência ergonômica de erros no Rust do zylos; não há mecanismo de agentes que o plano não cubra |
| 3 | [aappleby/smhasher](https://github.com/aappleby/smhasher) | descartar | Suíte de testes de qualidade e velocidade de funções de hash em C/C++ sem nenhuma relação com agentes de IA, gateways, sandbox ou protocolos do zylos; além disso não há arquivo de licença no repositório. |
| 4 | [rodrimati1992/const_panic](https://github.com/rodrimati1992/const_panic) | descartar | Biblioteca utilitária de panicking formatado em contexto const, bem feita, mas não relacionada a agentes de IA nem a nenhum mecanismo do plano do zylos. |
| 5 | [rodrimati1992/konst](https://github.com/rodrimati1992/konst) | descartar | Biblioteca utilitária de const fn em Rust (comparação, iteração, parsing em tempo de compilação), madura e com bom código, mas sem qualquer relação com agentes de IA, gateway, MCP, SOAR ou qualquer mecanismo do zylos. |
| 6 | [rodrimati1992/typewit](https://github.com/rodrimati1992/typewit) | descartar | Biblioteca de metaprogramação de tipos (type witnesses, TypeEq/TypeFn para const fn), sem relação com agentes de IA, gateway, ferramentas nem qualquer área do plano do zylos. |
| 7 | [rust-itertools/itertools](https://github.com/rust-itertools/itertools) | descartar | Biblioteca utilitária madura de adaptadores de iteradores, sem mecanismo reaproveitável para agentes; no máximo dependência direta de Cargo, não algo a garimpar. |
| 8 | [rust-lang-nursery/pin-utils](https://github.com/rust-lang-nursery/pin-utils) | descartar | Crate minúsculo e oficialmente descontinuado: todas as APIs são deprecated desde o Rust 1.68 em favor do `pin!` da std e do pin-project, sem nada reaproveitável ao zylos. |
| 9 | [rust-lang/crates.io-index](https://github.com/rust-lang/crates.io-index) | descartar | É só o índice do registro crates.io (arquivos de metadados por crate), sem nenhum código-fonte real, portanto nada a garimpar. |
| 10 | [rust-lang/futures-rs](https://github.com/rust-lang/futures-rs) | descartar | Biblioteca de fundamentos async (traits Future/Stream/Sink, canais, executor de referência) de utilidade geral já resolvida pelas dependências padrão do ecossistema Rust; não traz mecanismo concreto e novo para o zylos. |
| 11 | [rust-lang/libc](https://github.com/rust-lang/libc) | descartar | Biblioteca de bindings FFI para libc, infraestrutura genérica já implícita via ecossistema Rust, sem mecanismo relacionado a agentes de IA que o plano não cubra. |
| 12 | [rust-lang/log](https://github.com/rust-lang/log) | descartar | Biblioteca madura de logging facade, sem mecanismo novo que o plano do zylos não cubra (rastro já é tracing, item 14.6). |
| 13 | [rust-lang/socket2](https://github.com/rust-lang/socket2) | descartar | Biblioteca genérica de sockets de baixo nível (socket2), sem relação com agentes de IA; o zylos já resolve rede com crates padrão do ecossistema. |
| 14 | [rust-random/rand](https://github.com/rust-random/rand) | descartar | Biblioteca padrão de geração de números aleatórios em Rust, madura e genérica; não traz mecanismo novo a integrar, no máximo dependência direta do crates.io |
| 15 | [seanmonstar/httparse](https://github.com/seanmonstar/httparse) | descartar | Parser HTTP/1.x de baixo nível maduro e rápido, mas sem relação com agentes de IA; o zylos não implementa servidor HTTP próprio (usa axum/tower no gateway), então nada aqui é reaproveitável pelo plano atual. |
| 16 | [serde-rs/json](https://github.com/serde-rs/json) | descartar | serde_json é biblioteca madura de serialização JSON já de facto presente em qualquer projeto Rust; não há mecanismo novo e reaproveitável que o plano do zylos não cubra |
| 17 | [sfackler/foreign-types](https://github.com/sfackler/foreign-types) | descartar | Biblioteca de boilerplate para wrappers Rust sobre APIs C, sem relação com agentes de IA, gateway ou qualquer mecanismo do plano. |
| 18 | [simperfy/covid-19-api-philippines-doh](https://github.com/simperfy/covid-19-api-philippines-doh) | descartar | API REST Express de dados de COVID-19 nas Filipinas, sem nenhum mecanismo reaproveitável para agentes de IA em Rust; nada de gateway, sandbox, memória, MCP ou coordenação. |
| 19 | [sindresorhus/define-lazy-prop](https://github.com/sindresorhus/define-lazy-prop) | descartar | Micro utilitário JS de 429 bytes para definir propriedade lazy via Object.defineProperty, sem relação com agentes de IA em Rust. |
| 20 | [skywave/kv78turbo-ovapi](https://github.com/skywave/kv78turbo-ovapi) | descartar | API Python 2 legada (Python 2/uwsgi/Sphinx/Twisted) de dados de transporte público holandês (KV7/KV8/OV-API), sem licença e sem mecanismo reaproveitável para o zylos. |
| 21 | [soc/option-ext](https://github.com/soc/option-ext) | descartar | Micro-crate (2 KB de Rust) com extension trait trivial para Option; nada que o zylos não tenha nativamente em std. |
| 22 | [spechide/imdbot](https://github.com/spechide/imdbot) | descartar | Não há código algum: só README, LICENSE e templates de issue do GitHub, sem nenhum arquivo em Rust ou outra linguagem. |
| 23 | [statrs-dev/statrs](https://github.com/statrs-dev/statrs) | descartar | Biblioteca de estatística pura (distribuições, KDE, funções especiais) sem qualquer relação com agentes, gateway, MCP, RAG ou coordenação de agentes do zylos. |
| 24 | [steipete/birdclaw](https://github.com/steipete/birdclaw) | descartar | CLI/web local-first para o Twitter (TypeScript/React), sem Rust nem mecanismo de agente de IA; nada de gateway, sandbox, memória/RAG, MCP, ACP, SOAR ou coordenador de agentes; não serve ao zylos. |
| 25 | [tanchunsiong/zoom-webhook-signature-oauth-and-rest-api-development-sample-in-asp.net-core-c-](https://github.com/tanchunsiong/zoom-webhook-signature-oauth-and-rest-api-development-sample-in-asp.net-core-c-) | descartar | Exemplo tutorial em C#/ASP.NET Core para API de webhook/OAuth do Zoom, sem mecanismo reaproveitável para um projeto Rust de agentes de IA; linguagem, escopo e domínio (Zoom Meetings) não servem ao zylos. |
| 26 | [tanchunsiong/zoom-webhook-signature-oauth-and-rest-api-development-sample-in-java-spring-boot](https://github.com/tanchunsiong/zoom-webhook-signature-oauth-and-rest-api-development-sample-in-java-spring-boot) | descartar | Sem código real: 19 arquivos com 0 bytes de código e nenhum trecho — é só esqueleto Spring Boot vazio (scaffolding Gradle) para Zoom webhook/OAuth, tutorial sem implementação. |
| 27 | [tapjs/signal-exit](https://github.com/tapjs/signal-exit) | descartar | Biblioteca TypeScript/Node para interceptar saída de processo e sinais; não há código Rust nem mecanismo que o plano do zylos não cubra melhor (F13.8, F18.7, F20). |
| 28 | [teddriggs/darling](https://github.com/teddriggs/darling) | descartar | Biblioteca proc-macro para parsing de atributos em derivations, sem relação com agentes, gateways, sandbox ou qualquer mecanismo do plano do zylos. |
| 29 | [telegramplayground/free-movie-series-db-api](https://github.com/telegramplayground/free-movie-series-db-api) | descartar | Repositório sem nenhum código real (5 arquivos, 0 bytes de código, só README e templates), nada a analisar. |
| 30 | [thehive-project/thehivedocs](https://github.com/thehive-project/thehivedocs) | descartar | Não há código real: o repositório é só documentação/capturas de tela do TheHive (17 arquivos, 0 bytes de código, nenhuma linguagem), sem mecanismos reaproveitáveis. |
| 31 | [theoldreader/api](https://github.com/theoldreader/api) | descartar | Não há código nenhum: o repositório contém apenas licença, README e imagens de logo do The Old Reader, nada reaproveitável. |
| 32 | [tiangolo/fastapi](https://github.com/tiangolo/fastapi) | descartar | Framework web Python sem mecanismo reaproveitável em Rust para agentes; o que havia de útil (CI de dependências/conflitos) já está coberto no plano e os símbolos não conferem nos trechos. |
| 33 | [tim-kos/node-retry](https://github.com/tim-kos/node-retry) | descartar | Biblioteca JavaScript minúscula de retry com backoff exponencial, sem relação com agentes de IA e trivial de reimplementar em Rust; o plano já cobre resiliência equivalente. |
| 34 | [time-rs/time](https://github.com/time-rs/time) | descartar | Biblioteca genérica de datas/horas em Rust, madura e sem relação com agentes de IA; nada de mecanismo único reaproveitável pelo plano. |
| 35 | [toon-format/toon](https://github.com/toon-format/toon) | descartar | Biblioteca TypeScript de serialização JSON→formato compacto para LLMs; ideia já coberta pelo item 25.2 (eficiência de tokens) do plano e sem código reaproveitável em Rust. |
| 36 | [tormol/encode_unicode](https://github.com/tormol/encode_unicode) | descartar | Biblioteca utilitária madura e bem testada de codificação UTF-8/UTF-16, sem nenhum mecanismo ligado a agentes, gateways ou execução — nada que o plano não cubra com a std ou dependências existentes. |
| 37 | [transitland/transitland-datastore](https://github.com/transitland/transitland-datastore) | descartar | Datastore Rails de trânsito (GTFS) com API REST e workers Sidekiq: domínio, linguagem (Ruby) e mecanismos não têm relação com o gateway de agentes em Rust do zylos. |
| 38 | [vaquill-ai/awesome-legaltech](https://github.com/vaquill-ai/awesome-legaltech) | descartar | É só uma lista 'awesome' de links com CI de auditoria de links em Python; nada de código Rust ou mecanismo de agentes reutilizável. |
| 39 | [vinashmaya/claude-code-ui](https://github.com/vinashmaya/claude-code-ui) | descartar | É um dashboard TypeScript/React read-only que observa logs de sessão do Claude Code (~/.claude/projects/**/*.jsonl); sem licença, pequeno (32 KB) e o plano já cobre monitor de sessões, daemon e cockpit em Rust. |
| 40 | [vmcosta01/prudentiaos](https://github.com/vmcosta01/prudentiaos) | descartar | Projeto Python/Next.js de escritório de advocacia (pipeline jurídico, RAG Neo4j, skills contábeis em Markdown) sem licença e sem mecanismo reaproveitável que o plano do zylos (Rust) não cubra melhor. |
| 41 | [waza-ari/fastapi-keycloak-middleware](https://github.com/waza-ari/fastapi-keycloak-middleware) | descartar | Middleware Python/FastAPI de autenticação Keycloak, sem relação com o stack Rust do zylos e sem mecanismo não coberto pelo plano. |
| 42 | [withoutboats/heck](https://github.com/withoutboats/heck) | descartar | Biblioteca utilitária minúscula de conversão de nomes entre casos (snake, kebab, camel etc.), sem relação alguma com agentes de IA, gateway, ferramentas ou execução. |
| 43 | [xiph/ogg](https://github.com/xiph/ogg) | descartar | libogg é C para multiplexação de áudio (bitpacking, framing Ogg, CRC), sem relação com agentes de IA, gateways ou qualquer mecanismo do zylos. |
| 44 | [ywalia01/dune-api](https://github.com/ywalia01/dune-api) | descartar | API Express trivial sobre arrays estáticos de dados de Duna (livros, filmes, citações), sem nenhum mecanismo relevante ao zylos. |
| 45 | [zakarumych/allocator-api2](https://github.com/zakarumych/allocator-api2) | descartar | Crate de infraestrutura de alocação (fallback do allocator_api do std) sem relação com agentes de IA, gateways, RAG, MCP ou qualquer item do plano do zylos. |
| 46 | [zeit/ms](https://github.com/zeit/ms) | descartar | Biblioteca minúscula de conversão de tempo em TypeScript (~1 KB de código), sem qualquer mecanismo reaproveitável para o Rust do zylos. |
| 47 | [zoom/api-v1](https://github.com/zoom/api-v1) | descartar | É apenas o site de documentação da API v1 do Zoom (Middleman/Slate), sem código reaproveitável para agentes de IA. |
| 48 | [zoom/server-to-server-python-sample](https://github.com/zoom/server-to-server-python-sample) | descartar | Exemplo oficial mínimo da API do Zoom em Python/Flask (CRUD de reuniões, usuários e webinars com token Server-to-Server OAuth) sem nenhum mecanismo relevante para agentes de IA em Rust |
| 49 | [spacex/spacex-api](https://github.com/spacex/spacex-api) | indisponível | repositório inexistente ou privado |
| 50 | [wrightlab1/zoommailapi](https://github.com/wrightlab1/zoommailapi) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### retep998/winapi-rs — garimpar

- Código: 8169 arquivos, 24 KB; linguagens: rs 409 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE presentes por árvore; o resumo diz 'sem arquivo de licença' na raiz))
- Serve ao zylos: Nada para assimilar como código; no máximo servir de referência de constantes/assinaturas das APIs Win32 (Job Object, token restrito, named pipes) ao implementar o executor nativo do Windows (17.10/32.5) e o serviço do daemon (20.2). O plano já usa crates windows-* mais modernos, então é fonte de consulta, não dependência.
- Já no plano: 17.10, 17.11, 32.5, 20.2 cobrem o sandbox nativo e o serviço do Windows que usariam essas APIs; não há item para adotar o winapi-rs em si

✓ Crate no_std só para Windows que organiza milhares de declarações FFI em módulos por cabeçalho do SDK, ativados por features (km, shared, ucrt, um, vc, winrt) — `src/lib.rs` · `Interface`
✓ Trait para interfaces COM que expõe o IID via uuidof, padrão para interop COM que o app desktop Tauri do zylos não usa — `src/lib.rs` · `Class`
✓ Expõe APIs de Job Object, base para token restrito e limites de processo do sandbox nativo do Windows (itens 17.10/32.5) — `src/um/mod.rs` · `jobapi2`
✓ Expõe named pipes do Windows, relevantes para IPC do daemon/serviço do Windows (F20) — `src/um/mod.rs` · `namedpipeapi`
✓ Expõe SSPI/schannel e bcrypt, úteis para assinatura Ed25519/HMAC de recibos e plugins (35.1, 35.4) via APIs nativas — `src/shared/mod.rs` · `bcrypt`
✓ Módulo WinRT com HSTRING e ativação de classes WinRT — `src/winrt/mod.rs` · `hstring`
✓ Projeto em modo manutenção (sem licença consolidada no snapshot, mas LICENSE-APACHE/LICENSE-MIT por árvore); bindings já superados pelo crate windows/windows-sys — `Cargo.toml` · `build.rs`
✗ Contém definições de exportação de DLL por arquitetura (kernel32, advapi32 etc.), geradas em massa para i686/x86_64 — `i686/def/kernel32.def` · `kernel32`

### yaahc/displaydoc — garimpar

- Código: 34 arquivos, 33 KB; linguagens: rs 4 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (LICENSE-APACHE e LICENSE-MIT na árvore))
- Serve ao zylos: Serviria apenas como dependência direta para mensagens de erro legíveis nas crates do zylos (substituindo impls manuais de Display nos erros de gateway, sandbox, ferramentas etc.). Não traz mecanismo de agentes, MCP, RAG nem nada do escopo do plano; é ergonomia de código, não funcionalidade.
- Já no plano: não

✓ Expõe uma proc-macro derive que gera impl de core::fmt::Display a partir de doc comments das variantes — `src/lib.rs` · `derive_error`
✓ Parseia atributos doc e as opções ignore_extra_doc_attributes e prefix_enum_doc_attributes — `src/attr.rs` · `AttrsHelper`
✓ Transforma interpolação abreviada 'error {var}' em string de formato com argumentos gerados — `src/fmt.rs` · `expand_shorthand`
✓ Gera o impl de Display para structs, incluindo a cláusula where com bound Display implícito para genéricos — `src/expand.rs` · `ensure_where_clause_has_display_for_all_unconstrained_members`
✓ Usa autoref specialization para formatar Path e PathBuf corretamente quando a feature std está ativa — `src/expand.rs` · `PathToDisplayDoc`
✓ Compatível com no_std, com testes dedicados que variam por feature — `tests/no_std.rs` · `no_std`
✗ Tem testes de UI com saída de compilador esperada (.stderr) para casos de erro como doc não-string — `tests/compile_tests.rs` · `compile_tests`

### aappleby/smhasher — descartar

- Código: 47 arquivos, 68 KB; linguagens: cpp 24 arq., h 18 arq., c 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (City.cpp/City.h têm cabeçalho MIT do Google, mas o repositório como um todo não declara licença))
- Serve ao zylos: nada
- Já no plano: não

✓ Harness que roda testes de sanidade, velocidade, diferencial, avalanche, BIC e keysets sobre uma lista de hashes registrados (CRC32, MD5, SHA1, FNV, Murmur2/3, CityHash, SpookyHash etc.) — `src/main.cpp` · `HashInfo`
✓ Autoverificação no início comparando o resultado de cada hash com um valor de verificação esperado — `src/main.cpp` · `SelfTest`
✓ Teste de avalanche: vira um bit da chave e mede o viés de cada bit de saída, falhando acima de 1% — `src/AvalancheTest.h` · `calcBias`
✓ Teste de independência de bits de saída em variante com tabela de contagens — `src/AvalancheTest.h` · `BicTest3`
✓ Implementação do CityHash64 com caminhos por tamanho de entrada (0-16, 17-32, 33-64, >64 bytes) — `src/City.cpp` · `CityHash64`
✓ Utilitários de manipulação de bits sobre blobs (get/set/clear/flip, shifts e rotações) — `src/Bitvec.cpp` · `flipbit`
✓ Testes de keyset geram chaves cíclicas, esparsas, de dois bytes e de permutação — `src/main.cpp` · `CyclicKeyTest`

### rodrimati1992/const_panic — descartar

- Código: 86 arquivos, 35 KB; linguagens: rs 46 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: Zlib (LICENSE-ZLIB.md; sem LICENSE raiz))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa panic com formatação em contexto const via função const que concatena PanicVal em um buffer de tamanho fixo — `src/concat_panic_.rs` · `concat_panic`
✓ Oferece string em stack com capacidade const, com concat e conversão de PanicVal — `src/array_string.rs` · `ArrayString`
✓ Trait central de formatação em panics com kinds Display/Debug/alt e implementações para primitivas — `src/lib.rs` · `PanicFmt`
✓ Macro derive que gera formatação de panics para structs/enums do usuário — `const_panic_proc_macros/src/lib.rs` · `derive_const_debug`
✓ Limite de tamanho da mensagem configurável por variável de ambiente avaliado em const — `src/concat_panic_.rs` · `MAX_PANIC_MSG_LEN`
✓ Trait sealed de valores default em contexto const para primitivos — `src/const_default.rs` · `ConstDefault`
✓ Crate no_std com testes extensivos incluindo ui tests de erro de compilação — `tests/main_tests/ui_tests.rs` · `ui_tests`

### rodrimati1992/konst — descartar

- Código: 361 arquivos, 26 KB; linguagens: rs 97 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: Zlib (LICENSE-ZLIB.md; sem LICENSE na raiz além desse arquivo))
- Serve ao zylos: Nada. É uma biblioteca genérica de utilidades const-fn; nada de gateway, agentes, execução sandboxeada, memória/RAG ou interoperabilidade. O único uso marginal seria parsing em const de config, que o plano não precisa.
- Já no plano: não

✓ Fornece equivalentes const de funcionalidades do std: comparação, iteradores const, destruturação e parsing em tempo de compilação — `konst/src/lib.rs` · `Parser`
✓ Implementa parsing const de strings com o tipo Parser e tratamento de erros ParseError — `konst/src/parsing.rs` · `Parser`
✓ Macro proc-macro de destruturação em contexto const para contornar 'cannot drop in const' — `konst_proc_macros/src/lib.rs` · `__destructure__unwrap_pats`
✓ Construtor de arrays em contexto const (ArrayBuilder) com checagem de capacidade — `konst/src/array/array_builder.rs` · `ArrayBuilder`
✓ Iteradores const com coleção via macro collect_const! — `konst/src/iter/collect_const.rs` · `collect_const`
✓ Wrapper próprio de Ordering para comparação const (U8Ordering com LESS/GREATER/EQUAL) — `konst/src/__for_cmp_impls.rs` · `U8Ordering`
✓ Truques internos de transmutação via union Transmuter para tipagem em macros — `konst/src/__utils.rs` · `Transmuter`
✗ Crate no_std com features (iter, cmp, parsing) e testes de UI extensivos — `konst/tests/misc_tests/array_tests.rs` · `ArrayBuilder`

### rodrimati1992/typewit — descartar

- Código: 165 arquivos, 44 KB; linguagens: rs 37 arq.; licença detectada: sem arquivo de licença (modelo: Zlib (LICENSE-ZLIB.md; sem LICENSE principal))
- Serve ao zylos: nada
- Já no plano: não

✓ O crate existe para emular polimorfismo de traits em funções const, provando igualdade de parâmetros de tipo com enums testemunha — `src/lib.rs` · `TypeEq`
✓ Gera marcadores tipados para passar constantes como parâmetros de tipo (Bool, Char, U8...Usize) com comparação em tempo de compilação — `src/const_marker.rs` · `Usize`
✓ Macro proc-macro interna que reescreve blocos impl copiando spans de tokens para melhores erros de compilação — `typewit_proc_macros/src/lib.rs` · `__impl_with_span`
✓ Define funções de nível de tipo que projetam TypeEq de um tipo para outro (ex.: de índice genérico para tipo de retorno) — `src/lib.rs` · `TypeFn`
✓ Trait inseguro interno que marca tipos cujos bytes estão todos inicializados, com conversão para slice de bytes em const fn — `src/all_init_bytes.rs` · `AllInitBytes`
✓ Mecanismo para exigir que ao menos um argumento de tipo seja TypeNe, usado para provar desigualdade em zip de tuplas — `src/some_type_arg_is_ne.rs` · `SomeTypeArgIsNe`
✓ Testes de UI extensivos que fixam mensagens de erro de compilação das macros e construtores — `tests/misc_tests/stw_ui_tests/stw_macro_privacy-err.stderr` · `ui_tests`

### rust-itertools/itertools — descartar

- Código: 89 arquivos, 240 KB; linguagens: rs 63 arq.; licença detectada: sem arquivo de licença (modelo: Dupla MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE na raiz; sem campo de licença no resumo))
- Serve ao zylos: nada além de uso como dependência comum de Rust (itertools) em crates internos; não traz mecanismo de gateway, agente, RAG ou sandbox que o plano não tenha.
- Já no plano: não

✓ Crate de adaptadores de Iterator exportados pelo trait Itertools, com estruturas como Interleave e Product — `src/lib.rs` · `Itertools`
✓ Macro iproduct! gera produto cartesiano de múltiplos iteradores usando cons_tuples e cartesian_product — `src/lib.rs` · `iproduct`
✓ Adaptador interleave alterna elementos de dois iteradores com Fuse e implementação própria de size_hint e fold — `src/adaptors/mod.rs` · `Interleave`
✓ Produto cartesiano de dois iteradores implementado com buffer circular de índices e clone do segundo iterador — `src/adaptors/mod.rs` · `Product`
✓ Combinador array_windows produz janelas contíguas de tamanho N usando buffer circular interno — `src/array_impl.rs` · `ArrayWindows`
✓ Iterador de combinações k-ésimo lexicográficas genérico sobre índices (Vec ou array const) com contagem por binomial verificada — `src/combinations.rs` · `CombinationsGeneric`
✓ Combinações com reposição via índices monotônicos não estritos e contagem estrelas-e-barras — `src/combinations_with_replacement.rs` · `CombinationsWithReplacementGeneric`
✓ Função livre concat que reduz o iterador em um único elemento via Extend e Default — `src/concat_impl.rs` · `concat`

### rust-lang-nursery/pin-utils — descartar

- Código: 12 arquivos, 4 KB; linguagens: rs 3 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE presentes; sem arquivo LICENSE único))
- Serve ao zylos: nada
- Já no plano: não

✓ O crate declara que todas as APIs estão soft-deprecated ou deprecated desde o Rust 1.68, apontando para o macro `pin!` da std e para pin-project/pin-project-lite — `src/lib.rs` · `pin_mut`
✓ Macro que projeta um campo de struct como Pin<&mut T> usando Pin::map_unchecked_mut, marcado #[deprecated] por não ser seguro — `src/projection.rs` · `unsafe_pinned`
✓ Macro que retorna referência comum (não pinada) a um campo via Pin::get_unchecked_mut, também deprecated — `src/projection.rs` · `unsafe_unpinned`
✓ Macro que pina valor na pilha shadowing a variável original e chamando Pin::new_unchecked — `src/stack_pin.rs` · `pin_mut`
✓ Crate no_std com módulo privado __private reexportando core::pin::Pin — `src/lib.rs` · `__private`
✗ Há licença, só não como arquivo único chamado LICENSE: dual licensing Apache/MIT na árvore — `LICENSE-APACHE` · `LICENSE-APACHE`

### rust-lang/crates.io-index — descartar

- Código: 395723 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (não é um projeto de código, é o índice do registro crates.io))
- Serve ao zylos: nada
- Já no plano: não

✗ Não há nenhum arquivo de código-fonte na árvore; 395.723 arquivos e 0 bytes de código em qualquer linguagem, apenas entradas de diretório do índice — `2/ab` · `nenhum (não existe símbolo de código no trecho)`
✗ A árvore é organizada como prefixos de nome de crate (primeiras letras), estrutura típica de índice de registro, não de projeto — `1/a` · `nenhum (só caminho de índice)`
✗ O trecho central de arquivos é vazio: '(nenhum arquivo de código encontrado)', confirmando ausência de código para analisar — `2/io` · `nenhum`
✗ Não há Cargo.toml, src/, tests/ nem qualquer módulo Rust na árvore apresentada — `1/z` · `nenhum`
✗ Sem arquivo de licença identificável no resumo, pois não há projeto, só metadados de registro — `2/zz` · `nenhum`
✗ Cada caminho (ex.: 2/a4, 2/be) corresponde a uma partição alfanumérica do índice, sem funções, structs ou classes — `2/be` · `nenhum`

### rust-lang/futures-rs — descartar

- Código: 364 arquivos, 38 KB; linguagens: rs 238 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 OU MIT (LICENSE-APACHE e LICENSE-MIT em cada crate; sem LICENSE na raiz))
- Serve ao zylos: nada
- Já no plano: não

✓ Define as traits centrais de futuro e stream reexportadas como FusedFuture, Future, TryFuture, FusedStream, Stream, TryStream — `futures-core/src/lib.rs` · `FusedFuture`
✓ Define as traits de I/O assíncrono com métodos poll_read, poll_write_vectored, poll_flush e poll_close — `futures-io/src/lib.rs` · `AsyncRead`
✓ Define a trait Sink com o contrato de duas fases poll_ready/start_send e fechamento via poll_close — `futures-sink/src/lib.rs` · `Sink`
✓ Oferece executores embutidos: pool de threads (ThreadPool, spawn_ok) e executor de thread única (LocalPool, block_on) — `futures-executor/src/lib.rs` · `LocalPool`
✓ Fornece ferramentas de task: traits Spawn/LocalSpawn, ArcWake, FutureObj e noop_waker — `futures-task/src/lib.rs` · `FutureObj`
✓ Implementa canais assíncronos oneshot e mpsc multi-produtor/único-consumidor em crate no_std — `futures-channel/src/lib.rs` · `oneshot`
✓ Macros procedurais join!, try_join!, select!, select_biased! e stream_select! expostas como join_internal, select_internal etc. — `futures-macro/src/lib.rs` · `select_internal`
✓ Crate de utilidades de teste para futures: atributo #[futures_test::test] que roda com futures_executor::block_on, além de assert_unmoved e interleave_pending — `futures-test/src/lib.rs` · `interleave_pending`

### rust-lang/libc — descartar

- Código: 712 arquivos, 316 KB; linguagens: rs 489 arq., sh 18 arq., c 9 arq., py 4 arq., cpp 2 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE presentes; sem arquivo LICENSE único))
- Serve ao zylos: Nada diretamente: o zylos consome libc transitivamente por dependências Rust; os mecansimos próprios do repositório (testes de semver, ctest, matriz de CI) são infraestrutura de bindings, não de agentes, sandbox ou gateway.
- Já no plano: não

✓ Expõe bindings brutos de bibliotecas de sistema das plataformas (POSIX, Windows, Fuchsia etc.), sem lógica de aplicação — `src/lib.rs` · `pub use core::ffi::c_void`
✓ Define tipos e structs FFI do mundo Unix (timeval, sockaddr, sigaction etc.) para todas as variantes de SO — `src/unix/mod.rs` · `pub struct timespec`
✓ Contém a nova organização modular de bindings por biblioteca/plataforma (glibc, musl, bionic, apple etc.) via cfg_if — `src/new/mod.rs` · `mod bionic_libc`
✓ Suite de testes de conformidade que gera código C/Rust a partir de headers para validar os bindings — `ctest/src/generator.rs` · `generator`
✓ Testes de semver por plataforma com listas de símbolos esperados (linux.txt, windows.txt, wasi.txt etc.) — `libc-test/build/semver.rs` · `semver`
✓ Bindigs específicos de plataformas exóticas (TEE da Qualcomm, SOLID, teeos), irrelevantes ao domínio do zylos — `src/teeos/mod.rs` · `pthread_mutex_t`
✗ CI extensa com Dockerfiles para dezenas de alvos (android, musl, wasi, redox etc.) — `ci/run-docker.sh` · `run-docker`

### rust-lang/log — descartar

- Código: 25 arquivos, 115 KB; linguagens: rs 11 arq.; licença detectada: sem arquivo de licença (modelo: MIT OU Apache-2.0 (LICENSE-APACHE e LICENSE-MIT na árvore))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa um facade de logging com macros error/warn/info/debug/trace que despacham para um logger global instalado uma única vez — `src/lib.rs` · `set_logger`
✓ Otimização de nível máximo global via STATIC_MAX_LEVEL checada antes de cada chamada de log — `src/macros.rs` · `STATIC_MAX_LEVEL`
✓ Módulo de logging estruturado com chave-valor por registro, acessível por visitante de fonte — `src/kv/mod.rs` · `VisitSource`
✓ API privada que monta o Record com target, module_path e Location do chamador — `src/__private_api.rs` · `log_impl`
✓ Captura de valores estruturados via Debug/Display/Error/sval/serde conforme feature — `src/__private_api.rs` · `capture_serde`
✓ Serialização case-insensitive de Level e LevelFilter com serde — `src/serde.rs` · `LevelFilter`
✓ Tipo Key de chave estruturada com conversão de str/String/Cow — `src/kv/key.rs` · `ToKey`
✓ Teste de integração dos filtros de nível máximo por feature (Off até Trace) — `test_max_level_features/main.rs` · `LevelFilter`

### rust-lang/socket2 — descartar

- Código: 19 arquivos, 282 KB; linguagens: rs 6 arq.; licença detectada: sem arquivo de licença (modelo: Dupla MIT OR Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE))
- Serve ao zylos: Nada diretamente: é dependência de infraestrutura de rede que tokio/hyper já trazem de forma transitiva. No máximo, poderia ser citada como dependência opcional se o gateway precisar de opções avançadas de socket (TCP keepalive fino, SO_REUSEADDR, IPv6-only), o que o plano não pede.
- Já no plano: não

✓ Exporta Socket, SockAddr e SockRef com wrappers diretos sobre syscalls de socket, sem camada de agentes — `src/lib.rs` · `Socket`
✓ Cria sockets com flags comuns (close-on-exec, não herdável no Windows) via socket(2)/WSASocketW — `src/socket.rs` · `set_common_flags`
✓ Conecta com timeout implementado manualmente com poll/select — `src/socket.rs` · `connect_timeout`
✓ Aceita conexões usando accept4 com SOCK_CLOEXEC onde disponível e fallback para accept — `src/socket.rs` · `accept_raw`
✓ Constrói SockAddr a partir de sockaddr_storage com inicialização por callback — `src/sockaddr.rs` · `try_init`
✓ Permite configurar TcpStream da std via referência com ManuallyDrop — `src/sockref.rs` · `SockRef`
✓ Camada Unix usa libc diretamente com macro syscall e constantes TCP_KEEPIDLE/TCP_KEEPCNT — `src/sys/unix.rs` · `syscall`
✓ Camada Windows usa windows-sys/WinSock com tratamento especial de getsockopt booleano de 1 ou 4 bytes — `src/sys/windows.rs` · `Bool`

### rust-random/rand — descartar

- Código: 68 arquivos, 73 KB; linguagens: rs 39 arq.; licença detectada: sem arquivo de licença (modelo: MIT e Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE na raiz))
- Serve ao zylos: Nada como código a absorver; serviria apenas como dependência comum (ex.: jitter/backoff ou sortear exemplos em evals), caso do crates.io, sem garimpo. Licenças MIT e Apache-2.0 presentes na árvore (LICENSE-APACHE, LICENSE-MIT).
- Já no plano: não

✓ Expõe API de amostragem aleatória com gerador thread-local e funções de conveniência como random, random_range e random_bool — `src/lib.rs` · `random_range`
✓ Define a trait de interface de usuário para RNGs com métodos random, sample e fill sobre o tipo — `src/rng.rs` · `RngExt`
✓ Oferece geradores determinísticos (StdRng/ChaCha12, SmallRng/Xoshiro) e não determinísticos (SysRng, ThreadRng) selecionados por feature flags — `src/rngs/mod.rs` · `StdRng`
✓ Implementa distribuições de probabilidade sobre uma trait genérica de amostragem, incluindo Bernoulli e Uniform — `src/distr/mod.rs` · `StandardUniform`
✓ Amostragem de índices distintos com escolha automática de algoritmo (Floyd, inplace, rejeição, A-ExpJ ponderado) — `src/seq/index.rs` · `sample_weighted`
✓ Distribuição de índice ponderado com trait Weight e erros tipados (InvalidWeight, InsufficientNonZero, Overflow) — `src/distr/weighted/mod.rs` · `WeightedIndex`
✓ Amostragem de arrays de N índices via algoritmo de Floyd em no_std — `src/seq/mod.rs` · `sample_array`
✓ Crate no_std com prelude de reexportação de traits e geradores comuns — `src/prelude.rs` · `CryptoRng`

### seanmonstar/httparse — descartar

- Código: 28 arquivos, 131 KB; linguagens: rs 16 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (LICENSE-APACHE e LICENSE-MIT presentes))
- Serve ao zylos: nada
- Já no plano: não

✓ Parser incremental de requisições e respostas HTTP/1.x com estado Partial/Complete e configuração de tolerâncias (espaços múltiplos, cabeçalhos obsoletos multilinha) — `src/lib.rs` · `ParserConfig`
✓ Enum de erros de parsing específicos do HTTP (HeaderName, HeaderValue, TooManyHeaders, Version) — `src/lib.rs` · `Error`
✓ Iterador de bytes sobre ponteiros crus com invariante start <= cursor <= end para pular checagem de limites no parsing — `src/iter.rs` · `Bytes`
✓ Macros utilitárias para o laço de parsing, incluindo geração em tempo de compilação de tabelas de 256 booleans por padrão de bytes — `src/macros.rs` · `byte_map`
✓ Seleção condicional de backend SIMD: SWAR, SSE4.2, AVX2, NEON, com detecção em tempo de execução cacheada em AtomicU8 — `src/simd/runtime.rs` · `detect_runtime_feature`
✓ Varredura vetorial AVX2 que valida 32 bytes de URI em paralelo e conta trailing ones para achar o primeiro byte inválido — `src/simd/avx2.rs` · `match_uri_vectored`
✓ Testes que verificam que cada backend SIMD coincide exatamente com as tabelas de caracteres URI_MAP/HEADER_VALUE_MAP/TOKEN_MAP — `src/simd/avx2.rs` · `avx2_code_matches_uri_chars_table`
✓ Alvos de fuzz dedicados para cabeçalhos, chunk size, requisições e respostas — `fuzz/fuzz_targets/parse_headers.rs` · `parse_headers`

### serde-rs/json — descartar

- Código: 93 arquivos, 158 KB; linguagens: rs 39 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença MIT e Apache-2.0 (LICENSE-MIT e LICENSE-APACHE presentes; sem arquivo LICENSE único))
- Serve ao zylos: Nada como código a assimilar: é a dependência padrão de JSON do ecossistema Rust que o zylos já usa diretamente nas APIs, ferramentas e esquemas (27.x, 30.x).
- Já no plano: não

✓ Implementa deserialização JSON com limite de recursão de 128 níveis e recursos opcionais float_roundtrip, arbitrary_precision e unbounded_depth — `src/de.rs` · `Deserializer`
✓ Representa JSON como enum Value com variantes Null, Bool, Number, String, Array e Object — `src/value/mod.rs` · `Value`
✓ Fornece indexação de Value por string e por usize retornando Null em vez de panique quando o índice não existe — `src/value/index.rs` · `Index`
✓ Define categorização de erros de serialização em Io, Syntax, Data e Eof, com linha e coluna do erro — `src/error.rs` · `ErrorCode`
✓ Reimplementa Write de std::io de forma infalível para suporte no_std com feature alloc — `src/io/core.rs` · `Write`
✓ Contém parser de floats derivado do crate lexical para round-trip confiável de valores de ponto flutuante — `src/lexical/mod.rs` · `parse_truncated_float`
✓ Mapa de objeto JSON com opção preserve_order usando IndexMap em vez de BTreeMap — `src/map.rs` · `Map`

### sfackler/foreign-types — descartar

- Código: 22 arquivos, 21 KB; linguagens: rs 5 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT/Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE por crate; o relatório diz 'sem arquivo de licença', mas a árvore mostra as licenças))
- Serve ao zylos: nada
- Já no plano: não

✓ Define os traits inseguros `ForeignType` e `ForeignTypeRef` que ligam um wrapper Rust a um tipo C bruto com `from_ptr`/`as_ptr`/`into_ptr` — `foreign-types-shared/src/lib.rs` · `ForeignType`
✓ Tipo opaco newtype que serve de base para o tipo emprestado (referência) de um tipo estrangeiro — `foreign-types-shared/src/lib.rs` · `Opaque`
✓ Macro `foreign_type!` que delega para um proc-macro que gera o boilerplate do wrapper — `foreign-types/src/lib.rs` · `foreign_type_impl`
✓ Proc-macro que faz parse da entrada com `syn` e gera código via `quote` — `foreign-types-macros/src/lib.rs` · `foreign_type_impl`
✓ Gera automaticamente `Deref`/`DerefMut` do tipo dono para o tipo de referência — `foreign-types-macros/src/build.rs` · `build_deref_impls`
✓ Gera `Drop` chamando a função `drop` C declarada na macro — `foreign-types-macros/src/build.rs` · `build_drop_impl`
✓ Gera `Clone`/`ToOwned` a partir de uma função C de duplicação opcional — `foreign-types-macros/src/build.rs` · `build_clone_impl`
✓ Parser da sintaxe da macro aceita palavras-chave customizadas `Sync`, `Send`, `CType`, `drop`, `clone` e `PhantomData` — `foreign-types-macros/src/parse.rs` · `ForeignType`

### simperfy/covid-19-api-philippines-doh — descartar

- Código: 40 arquivos, 36 KB; linguagens: ts 18 arq., js 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express com rotas /api/get, /timeline, /top-regions, /summary e /facilities que consultam um adapter de banco e paginam resultados — `src/app.ts` · `jsonRespInterface`
✓ Adapter de banco com implementações MongoDB e CSV escolhidas por variável de ambiente DATABASE_TYPE — `src/Database/DatabaseAdapter.ts` · `DatabaseAdapter`
✓ Cliente Google Drive como singleton que autoriza via service account JWT e baixa o CSV mais recente do data drop do DOH — `src/GoogleDriveApiClient.ts` · `GoogleDriveApi`
✓ Download de arquivos do Drive em stream para pasta tmp com controle de progresso e deduplicação por folder ID anterior — `src/GoogleDriveApiFileManager.ts` · `downloadLatestFileFromDataDrop`
✓ Extração de link de pasta via regex sobre texto de PDF parseado — `src/PDFHandler.ts` · `PDFHandler`
✓ Classes de domínio com getters/setters para casos e leitos de facilidades, tipagem fraca com index signature any — `src/CaseInformation.ts` · `CaseInformation`
✓ Logger de atualizações com padrão singleton e branch por tipo de banco — `src/DBLogger.ts` · `DBLogger`
✓ Cache HTTP de 6 horas com apicache e auto-update por setInterval configurável — `src/app.ts` · `autoUpdate`

### sindresorhus/define-lazy-prop — descartar

- Código: 14 arquivos, 1 KB; linguagens: js 2 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Função exportada que define propriedade lazy em objeto, avaliando o getter uma única vez e substituindo a propriedade pelo valor — `index.js` · `defineLazyProperty`
✓ Após o primeiro acesso, a propriedade é redefinida como valor comum (writable, enumerable) — `index.js` · `define`
✓ Setter permite sobrescrever o valor sem reavaliar o getter — `index.js` · `define`
✓ Teste de tipo verifica que o tipo retornado do getter é propagado e que propriedades ausentes dão erro — `index.test-d.ts` · `expectType`
✓ Teste unitário confirma que o getter roda só uma vez mesmo com múltiplos acessos e escrita posterior — `test.js` · `test`
✗ Projeto é só biblioteca npm de 14 arquivos com testes e CI, sem executor, gateway ou agente — `package.json` · `package.json`

### skywave/kv78turbo-ovapi — descartar

- Código: 17 arquivos, 75 KB; linguagens: py 10 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Parser do formato binário de feed KV8 em texto delimitado por '\|' com tabelas meta/campos/valores — `ctx.py` · `ctx`
✓ Serviço uWSGI que busca paradas de ônibus no PostgreSQL via PostGIS (ST_Distance, <->) e responde JSON — `halte-db.py` · `queryStops`
✓ Busca de paradas via servidor Sphinx full-text (SphinxClient na porta 9312) com pesos de campo — `halte-db.py` · `searchStops`
✓ Loop Twisted que consulta o banco KV7 a cada 60s e empurra horários previstos por ZeroMQ PUSH — `kv7-db-auto.py` · `fetchandpush`
✓ Assinante ZeroMQ SUB de feed de trens NS que converte mensagens AVT para o esquema KV6 — `nsavt.py` · `convertkv`
✓ Serviço de agregação em memória de passagens por TimingPointCode/jornada com detecção de atraso crescente — `kv78turbo-api.py` · `setDelayIncrease`
✓ Cliente uWSGI com cache TTL de ~1000s na frente do socket ZeroMQ REQ — `kv78turbo-client.py` · `KV78Client`
✓ Wrapper que invoca o binário rrdtool via os.popen4 para criar/atualizar/gerar gráficos de taxa de atualizações — `rrd.py` · `RRD`

### soc/option-ext — descartar

- Código: 7 arquivos, 3 KB; linguagens: rs 2 arq.; licença detectada: MPL-2.0 (modelo: MPL-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Define um extension trait OptionExt<T> para Option com três métodos utilitários — `src/lib.rs` · `OptionExt`
✓ Método contains verifica se a Option é Some com valor igual ao dado — `src/impl.rs` · `contains`
✓ Método map_or2 apenas delega para Option::map_or do std — `src/impl.rs` · `map_or2`
✓ Método map_or_else2 apenas delega para Option::map_or_else do std — `src/impl.rs` · `map_or_else2`
✓ Implementação do trait aplicada a Option<T> via impl genérico — `src/impl.rs` · `impl<T> OptionExt<T> for Option<T>`
✗ Projeto minúsculo: 7 arquivos, ~3 KB, apenas 2 arquivos Rust — `Cargo.toml` · `mod r#impl`

### spechide/imdbot — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Licença AGPL-3.0 presente, mas sem código ao qual se aplicar — `LICENSE` · `LICENSE`
✗ A árvore tem 5 arquivos e nenhum com código (bytes de linguagem: nenhuma) — `README.md` · `README.md`
✗ Apenas arquivos de metadados e templates de issue do GitHub — `.github/ISSUE_TEMPLATE/bug-report-template.md` · `bug-report-template.md`
✗ Arquivo de financiamento do GitHub, não de código — `.github/FUNDING.yml` · `FUNDING.yml`
✗ Resumo informa 'Tamanho: 0 KB' e 'nenhum arquivo de código encontrado' — `README.md` · `README.md`

### statrs-dev/statrs — descartar

- Código: 95 arquivos, 39 KB; linguagens: rs 77 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa dezenas de distribuições estatísticas com traits de CDF/PDF/moments — `src/distribution/mod.rs` · `ContinuousCDF`
✓ Distribuição binomial com pmf, cdf e amostragem condicionada à feature rand — `src/distribution/binomial/mod.rs` · `Binomial`
✓ Estimativa de densidade por k-vizinhos com k-d tree e escolha de k pela fórmula de Orava — `src/density/mod.rs` · `nearest_neighbors`
✓ KNN e KDE como estimadores de densidade separados — `src/density/knn.rs` · `knn_pdf`
✓ Testes estatísticos clássicos (KS, t, Mann-Whitney, Fisher) — `src/stats_tests/mod.rs` · `fishers_exact`
✓ Funções especiais (gamma, beta, erf, fatorial) usadas pelas distribuições — `src/function/mod.rs` · `double_double`
✓ Estatísticas online/acumuladas sobre iteradores — `src/statistics/mod.rs` · `online`
✓ Crate no_std com forbid(unsafe_code) — `src/lib.rs` · `prec`

### steipete/birdclaw — descartar

- Código: 569 arquivos, 44 KB; linguagens: ts 198 arq., tsx 65 arq., mjs 14 arq., sh 2 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É um workspace local-first de Twitter em TypeScript (CLI + React/TanStack), sem agentes de IA, gateway de modelos ou qualquer protocolo de interoperabilidade; o domínio e a pilha não cruzam com as fases do zylos.
- Já no plano: não

✓ CLI Commander com subcomandos registrados para search, DMs, sync, jobs, moderação, inbox e grafo, com modo de saída --json — `src/cli.ts` · `runCli`
✓ Comandos de moderação que operam blocklist e mutes localmente com sincronização para a rede remota — `src/cli-moderation.ts` · `registerModerationCommands`
✓ Roteador web TanStack com rotas locais de timeline, DMs, inbox, rede e API interna — `src/routeTree.gen.ts` · `getRouter`
✓ Seleção de conta por hook preAction que injeta credenciais OAuth em variável de ambiente e a restaura depois — `src/cli/command-context.ts` · `configureOperationAccountSelection`
✓ Contexto de comando com sincronização automática de backup antes de leituras e depois de escritas — `src/cli/command-context.ts` · `createCommandContext`
✓ Importação de arquivo de blocklist em formato de linhas delimitadas — `src/cli-moderation.ts` · `importBlocklist`
✓ Enriquecimento de itens de DM com resolução de perfis e expansão de URLs — `src/cli/dm-command-helpers.ts` · `enrichDmItems`
✓ Validação de opções numéricas da CLI (inteiros não negativos, limites finitos) via hook preAction — `src/cli/numeric-options.ts` · `configureNumericOptions`

### tanchunsiong/zoom-webhook-signature-oauth-and-rest-api-development-sample-in-asp.net-core-c- — descartar

- Código: 17 arquivos, 17 KB; linguagens: cs 7 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Mapeia rotas HTTP mínimas (webhook, OAuth redirect, chamada à API REST, S2S OAuth, refresh token, Meeting SDK) num app ASP.NET Core minimalista — `Program.cs` · `app.MapGet`
✓ Responde ao endpoint de validação de webhook do Zoom computando HMAC-SHA256 do plainToken com chave vazia e ecoando plainToken/encryptedToken — `webhook.cs` · `PostWebhook`
✓ Troca código de autorização por token de acesso do Zoom via POST com Basic Auth em credenciais codificadas em Base64 — `redirectforoauth.cs` · `RedirectForOauth`
✓ Implementa refresh token OAuth enviando grant_type=refresh_token com Basic Auth e extraindo access_token do JSON — `oauthrefreshtoken.cs` · `OauthRefreshToken`
✓ Obtém token Server-to-Server OAuth usando account_credentials e account_id do ambiente — `s2soauth.cs` · `S2SOauth`
✓ Gera JWT HS256 (com iat/exp/tokenExp) assinado com segredo do Meeting SDK via JwtSecurityToken/JwtSecurityTokenHandler — `meetingsdk.cs` · `GenerateSignature`
✓ Cria reunião no Zoom chamando https://api.zoom.us/v2/users/me/meetings com Bearer token vindo da query string — `callapi.cs` · `CallAPI`
✓ Credenciais lidas de variáveis de ambiente carregadas de arquivo .env via dotenv.net (MSDK_CLIENT_ID, OAUTH_CLIENT_SECRET, S2S_OAUTH_ACCOUNT_ID etc.) — `Program.cs` · `DotEnv.Load`

### tanchunsiong/zoom-webhook-signature-oauth-and-rest-api-development-sample-in-java-spring-boot — descartar

- Código: 19 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Controllers Java listados mas sem nenhum trecho de código extraído, indicando arquivos vazios ou só declaração — `demo/src/main/java/com/example/demo/WebhookController.java` · `WebhookController`
✓ Único teste é o de inicialização padrão do Spring Boot — `demo/src/test/java/com/example/demo/DemoApplicationTests.java` · `DemoApplicationTests`
✓ Ponto de entrada padrão do Spring Boot sem nada além do bootstrap — `demo/src/main/java/com/example/demo/DemoApplication.java` · `DemoApplication`
✓ Controles de token S2S e JWT presentes só como nomes, sem implementação no resumo — `demo/src/main/java/com/example/demo/S2SGetAccessTokenController.java` · `S2SGetAccessTokenController`
✗ Nenhum byte de código em nenhuma linguagem; a árvore tem apenas scaffolding Gradle, config e controllers stub — `demo/build.gradle` · `build.gradle`
✗ Configuração de propriedades Spring sem lógica verificável — `demo/src/main/resources/application.properties` · `application.properties`

### tapjs/signal-exit — descartar

- Código: 54 arquivos, 13 KB; linguagens: sh 3 arq., ts 3 arq., js 1 arq.; licença detectada: LICENSE.md: # Blue Oak Model License  (modelo: Blue Oak Model License)
- Serve ao zylos: nada
- Já no plano: não

✓ Captura sinais (SIGHUP, SIGINT, SIGTERM etc.) e emite evento 'exit'/'afterExit' antes do processo morrer, reenviando o sinal se nenhum handler o tratar — `src/index.ts` · `SignalExit`
✓ Faz monkey-patch de process.reallyExit e process.emit para disparar handlers em exit normal — `src/index.ts` · `#processReallyExit`
✓ Emitter global singleton via Symbol.for para compartilhar estado entre instâncias do módulo — `src/index.ts` · `Emitter`
✓ Define lista de sinais fatais por plataforma (POSIX vs Windows, extras só no Linux), excluindo SIGKILL/SIGSEGV/SIGBUS/SIGFPE/SIGILL — `src/signals.ts` · `signals`
✓ Shim de browser que não faz nada, mantendo a mesma assinatura da API — `src/browser.ts` · `onExit`
✓ Fallback no-op quando o objeto process não é instrumentável (processOk falha) — `src/index.ts` · `SignalExitFallback`
✓ Opção alwaysLast registra handler na fila afterExit, executado por último — `src/index.ts` · `onExit`
✗ Testes de integração cobrindo multi-exit, load/unload múltiplo e sinais como SIGINT/SIGTERM/SIGKILL — `test/all-integration-test.ts` · `signal-exit-test`

### teddriggs/darling — descartar

- Código: 193 arquivos, 65 KB; linguagens: rs 82 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca declarativa para parsing de atributos em proc-macros, com traits como FromDeriveInput e FromMeta — `src/lib.rs` · `FromDeriveInput`
✓ Gera implementações de traits via derive, com codegen modular para cada trait (from_meta_impl, from_derive_impl etc.) — `core/src/codegen/mod.rs` · `FromMetaImpl`
✓ Tipo de erro que acumula múltiplos erros de compilação com span e sugestões em vez de falhar no primeiro — `core/src/error/mod.rs` · `Error::multiple`
✓ Opções do derive controlam default, rename_all, bound, transparent e nome do crate — `core/src/options/core.rs` · `Core`
✓ Middleware ParseAttribute/ParseData para extrair valores de atributos e corpo do derive input acumulando erros — `core/src/options/mod.rs` · `ParseAttribute`
✓ Rastreio de uso de parâmetros genéricos e lifetimes para gerar bounds mínimos nas impls geradas — `core/src/usage/mod.rs` · `CollectTypeParams`
✓ Utilitários de parsing de atributos como Flag, Override e SpannedValue — `core/src/util/mod.rs` · `SpannedValue`

### telegramplayground/free-movie-series-db-api — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Nenhuma linguagem com bytes de código é reportada no resumo, confirmando a ausência de implementação — `LICENSE` · `LICENSE`
✓ Licença AGPL declarada, mas sem código sob licença para avaliar restrições práticas — `LICENSE` · `LICENSE`
✗ A árvore contém apenas README, LICENSE e arquivos de configuração da comunidade, sem nenhum arquivo de código — `README.md` · `README.md`
✗ A pasta de CI contém só FUNDING e templates de issue, sem workflows de build ou teste — `.github/FUNDING.yml` · `.github/FUNDING.yml`
✗ Não há funções, structs ou mecanismos reaproveitáveis: o trecho de código central está vazio — `.github/ISSUE_TEMPLATE/bug-report-template.md` · `bug-report-template.md`

### thehive-project/thehivedocs — descartar

- Código: 17 arquivos, 0 KB; linguagens: nenhuma; licença detectada: AGPL (modelo: AGPL-3.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Licença AGPL-3.0 declarada no repositório — `LICENSE` · `LICENSE`
✗ Repositório sem nenhum byte de código, apenas 17 arquivos de documentação — `README.md` · `README.md`
✗ Conteúdo é imagens de interface do produto (login, métricas de caso, templates) — `images/thehive-login_page.png` · `thehive-login_page.png`
✗ Imagens de treinamento/máquina virtual incluídas, confirmando natureza de docs — `images/training-vm-vmware-fusion-ova-upgrade_msg.png` · `training-vm-vmware-fusion-ova-upgrade_msg.png`
✗ Árvore sem diretórios de código (nenhum crate, fonte ou build file) — `.gitignore` · `.gitignore`

### theoldreader/api — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: Creative Commons Legal Code  (modelo: Creative Commons Legal Code (LICENSE))
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore tem 9 arquivos e nenhum arquivo de código; não há nenhum trecho de código-fonte no resumo — `LICENSE` · `Creative Commons Legal Code`
✓ README.md é documentação de API sem trecho de código associado no resumo — `README.md` · `The Old Reader API`
✓ Licença do repositório é Creative Commons Legal Code, não licença de software — `LICENSE` · `Creative Commons Legal Code`
✗ Demais arquivos são apenas imagens e arquivo de desenho vetorial do ícone do projeto — `media/oldreader-icon.ai` · `oldreader-icon`

### tiangolo/fastapi — descartar

- Código: 3291 arquivos, 5 KB; linguagens: py 562 arq., sh 5 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é Python e o padrão de gateway HTTP/OpenAPI já está coberto pelo gateway do zylos. No máximo, exemplos de workflows de CI como inspiração, já previstos.
- Já no plano: F13.9 (cargo deny e auditoria), F26.6 (SBOM), F28.8 (OpenAPI)

✓ O pacote principal do repositório é um shim que só reexporta o CLI do pacote externo fastapi_cli e levanta erro se não instalado — `fastapi/cli.py` · `cli_main`
✓ Maior parte do repositório são páginas de documentação traduzidas em vários idiomas, não código — `docs/de/docs/index.md` · `FastAPI`
✓ Exemplos de código são tutoriais com banco em memória e token falso para testes — `docs_src/app_testing/app_b/main.py` · `fake_secret_token`
✓ Exemplo de aplicação maior apenas inclui routers com dependências de cabeçalho — `docs_src/bigger_applications/app/main.py` · `include_router`
✓ Padrão de configuração via Settings com cache por lru_cache e Depends — `docs_src/settings/app02/main.py` · `get_settings`
✗ CI de guardas de dependências e detecção de conflitos existe como workflows, mas sem símbolo de código nos trechos — `.github/workflows/guard-dependencies.yml` · `guard-dependencies`

### tim-kos/node-retry — descartar

- Código: 19 arquivos, 6 KB; linguagens: js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera lista de timeouts com backoff exponencial configurável (retries, factor, minTimeout, maxTimeout, randomize) — `lib/retry.js` · `timeouts`
✓ Calcula cada timeout individual com fator exponencial e teto maxTimeout — `lib/retry.js` · `createTimeout`
✓ Envolve métodos de um objeto com lógica de retry por callback — `lib/retry.js` · `wrap`
✓ Classe que mantém timeouts originais, erros acumulados, contagem de tentativas e opções (forever, maxRetryTime, unref) — `lib/retry_operation.js` · `RetryOperation`
✓ Agenda a próxima tentativa via setTimeout, recolhendo timeouts e tratando modo forever com cache — `lib/retry_operation.js` · `retry`
✓ Executa a função alvo com timeout opcional por operação e unref do timer — `lib/retry_operation.js` · `attempt`
✓ Retorna o erro mais frequente entre as tentativas como erro principal — `lib/retry_operation.js` · `mainError`

### time-rs/time — descartar

- Código: 225 arquivos, 37 KB; linguagens: rs 140 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT OU Apache-2.0 (LICENSE-MIT e LICENSE-Apache presentes; o resumo aponta 'sem arquivo de licença' genérico, mas os arquivos existem na árvore))
- Serve ao zylos: Como dependência pronta do crates.io apenas, se o zylos precisar de datas/horas em Rust; nenhum código ou mecanismo específico a assimilar.
- Já no plano: não

✓ Crate no_std de tipos de data/hora (Date, OffsetDateTime, Timestamp, UtcOffset) reexportados do núcleo — `time/src/lib.rs` · `OffsetDateTime`
✓ Macros proc para construção de datas/horas verificada em tempo de compilação — `time-macros/src/lib.rs` · `impl_macros`
✓ Parser de descrições de formato com lexer/AST e otimização para item de formato possuído — `time-macros/src/format_description/mod.rs` · `parse_with_version`
✓ Suporte a formatos well-known RFC3339, RFC2822 e ISO8601 — `time/src/format_description/well_known/rfc3339.rs` · `Rfc3339`
✓ Obtenção do offset UTC local por plataforma (Unix, Windows, WASM) — `time/src/sys/local_offset_at/mod.rs` · `local_offset_at`
✓ Benchmarks Criterion com threshold de ruído configurado — `time/benchmarks/main.rs` · `setup_benchmark`
✓ Erros unificados do crate (ComponentRange, ConversionRange, ParseFromDescription etc.) — `time/src/error/mod.rs` · `Error`
✗ Serialização serde com representações legíveis e binárias para timestamps em várias unidades — `time/src/serde/timestamp/nanoseconds.rs` · `mod serde`

### toon-format/toon — descartar

- Código: 150 arquivos, 21 KB; linguagens: ts 57 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de serializar resultados de ferramentas em formato compacto para economizar tokens é pertinente, mas o plano já cobre isso no item 25.2 e o código é TypeScript/Node — teria de ser reescrito do zero em Rust. No máximo serve como referência de especificação (SPEC.md) se 25.2 optar por um formato textual compacto.
- Já no plano: 25.2 (eficiência de tokens); tangencialmente 34.21 (índice de ferramentas por nome, esquema sob demanda)

✓ Implementa codificação de JSON para o formato TOON como linhas de texto, com delimitadores configuráveis (vírgula, tab, pipe) e tamanho de indentação — `packages/toon/src/index.ts` · `encodeLines`
✓ Decodificador de streaming que emite eventos estruturados (startObject, endObject, key, primitive) sem construir a árvore completa em memória — `packages/toon/src/index.ts` · `decodeStreamSync`
✓ CLI Node.js que converte arquivos entre JSON e TOON via stdin/arquivo, com detecção automática de modo e estatísticas de economia de tokens — `packages/cli/src/index.ts` · `mainCommand`
✓ O CLI estima tokens do JSON versus TOON usando a biblioteca externa tokenx e reporta a percentagem economizada — `packages/cli/src/conversion.ts` · `encodeToToon`
✓ Renderiza erros de decodificação com número da linha, a linha fonte e um acento circunflexo sob o caractere problemático — `packages/cli/src/format-error.ts` · `formatDecodeError`
✓ Reconstrói JSON a partir do fluxo de eventos do decodificador com uma pilha de contextos de objeto/array — `packages/cli/src/json-from-events.ts` · `jsonStreamFromEvents`
✓ Conjunto de benchmark de precisão de recuperação que gera perguntas (recuperação de campo, agregação, filtragem, consciência estrutural) sobre datasets — `benchmarks/src/questions/index.ts` · `generateQuestions`
✗ Testes de segurança de decodificação e codificação existem no pacote central — `packages/toon/test/decode-security.test.ts` · `decode-security`

### tormol/encode_unicode — descartar

- Código: 29 arquivos, 106 KB; linguagens: rs 13 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: Dupla Apache-2.0 / MIT (LICENSE-APACHE e LICENSE-MIT; sem arquivo LICENSE único))
- Serve ao zylos: Nada. O zylos não manipula UTF-16 manualmente nem decodifica fluxos de bytes de texto em código próprio; qualquer necessidade de validação UTF-8 já é coberta pela std e pelas dependências atuais.
- Já no plano: não

✓ Fornece um tipo de codepoint armazenado em UTF-16 (unidades fixas [u16;2]) com conversões de/para char, UTF-8 e strings — `src/utf16_char.rs` · `Utf16Char`
✓ Iterador que decodifica UTF-8 de um byte iterator em Utf8Char com erro por byte consumido, reencolando bytes após erro numa pilha interna — `src/decoding_iterators.rs` · `Utf8CharMerger`
✓ Enum detalhado de causas de erro UTF-8 (overlong, surrogato reservado, codepoint alto), com nota explícita de risco de segurança de validação — `src/errors.rs` · `Utf8ErrorKind`
✓ Extension traits que adicionam conversões UTF-8/UTF-16 a char, u8, u16, str, slices e iteradores, incluindo variantes unchecked otimizadas branchless — `src/traits.rs` · `CharExt`
✓ Iteradores que decodificam slices de u16 em codepoints com tratamento de surrogatos órfãos — `src/decoding_iterators.rs` · `Utf16CharMerger`
✓ Splitter de iterador de Utf16Char em unidades u16, ~2x mais rápido que flat_map — `src/utf16_iterators.rs` · `Utf16CharSplitter`
✓ Suporta modo no_std e integração opcional com o crate ascii — `src/lib.rs` · `Utf8Char`
✓ Suíte de testes exaustivos e fuzz targets dedicados para decodificação — `tests/exhaustive.rs` · `Utf8Char`

### transitland/transitland-datastore — descartar

- Código: 486 arquivos, 38 KB; linguagens: rb 213 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Modelo Changeset aplica payloads de mudança em transação, com checagem de qualidade e ciclo de issues — `app/models/changeset.rb` · `apply!`
✓ ChangePayload valida o payload JSON contra esquemas em app/models/json_schemas e itera sobre tipos de entidade — `app/models/change_payload.rb` · `payload_validation_errors`
✓ Feed valida URLs por tipo (static_current etc.) e rastreia versões ativas por sha1 — `app/models/feed.rb` · `validate_urls`
✓ FeedScheduleImport propaga sucesso/falha da importação para o feed_version_import pai — `app/models/feed_schedule_import.rb` · `all_succeeded?`
✓ Entidade polimórfica liga entidades importadas a feed e feed_version com unicidade por gtfs_id — `app/models/entity_imported_from_feed.rb` · `EntityImportedFromFeed`
✓ Entidade com issues valida que o atributo existe na entidade — `app/models/entity_with_issues.rb` · `entity_attribute_exists?`
✓ Trial de changeset roda apply! em transação com rollback para testar antes de aplicar — `app/models/changeset.rb` · `trial_succeeds?`

### vaquill-ai/awesome-legaltech — descartar

- Código: 13 arquivos, 6 KB; linguagens: py 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Python que extrai URLs de repositórios GitHub do README via regex — `.github/scripts/staleness_audit.py` · `extract_repos`
✓ Consulta a API do GitHub para checar se repo está arquivado — `.github/scripts/staleness_audit.py` · `fetch_repo`
✓ Flagga repos sem push há mais de STALE_MONTHS (padrão 18) — `.github/scripts/staleness_audit.py` · `main`
✓ Normaliza nomes de repo removendo sufixo .git — `.github/scripts/staleness_audit.py` · `normalize_repo`
✓ Workflow de CI que audita entradas obsoletas — `.github/workflows/staleness-audit.yml` · `staleness_audit.py`
✓ Verificação de links quebrados em CI — `.github/workflows/link-check.yml` · `link-check`
✗ Verificação de entradas em PRs via workflow — `.github/workflows/pr-entry-check.yml` · `pr-entry-check`

### vinashmaya/claude-code-ui — descartar

- Código: 56 arquivos, 32 KB; linguagens: ts 21 arq., tsx 6 arq., sh 5 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada diretamente: é código TypeScript acoplado ao formato de log do Claude Code, e o zylos já planeja monitor de execução em segundo plano (37.14), rastro visual (23.9) e daemon (F20) em Rust. O único padrão transferível é usar ganchos para marcar estados da sessão, já previsto no item 37.3.
- Já no plano: 37.3, 37.14, 23.9, F20

✓ Daemon observa arquivos JSONL de sessão do Claude Code e emite eventos de sessão (criada, atualizada, apagada) — `packages/daemon/src/cli.ts` · `SessionWatcher`
✓ Máquina de estados da sessão derivada do log, com estados working/waiting/approval/idle — `packages/daemon/src/status.ts` · `getStatusKey`
✓ Publica o estado das sessões num servidor de streams duráveis (porta 4450, stream /sessions) — `packages/daemon/src/server.ts` · `StreamServer`
✓ Instala hooks do Claude Code (UserPromptSubmit, PermissionRequest, Stop, SessionEnd) que gravam arquivos de sinal para detectar estado — `packages/daemon/scripts/setup-hooks.sh` · `permission-request.sh`
✓ Extrai informações de repositório Git (URL de origin, owner/repo, branch) lendo .git/config e .git/HEAD, com cache de 1 minuto — `packages/daemon/src/git.ts` · `getGitInfoCached`
✓ Extrai saída recente e ferramenta pendente (Edit/Write/Bash/Task etc.) das entradas do log para exibição ao vivo — `packages/daemon/src/server.ts` · `extractRecentOutput`
✓ Resumo e objetivo da sessão gerados por IA a partir do log — `packages/daemon/src/summarizer.ts` · `generateAISummary`
✓ Interface web kanban de sessões agrupadas por repositório, com consulta ao stream — `packages/ui/src/hooks/useSessions.ts` · `groupSessionsByRepo`

### vmcosta01/prudentiaos — descartar

- Código: 2587 arquivos, 67 KB; linguagens: py 163 arq., tsx 70 arq., sh 11 arq., ts 4 arq., mjs 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Ideias conceituais (prazo determinístico sem LLM, gate de regressão de benchmark) já existem no plano (F21, F13.5, 26.7); nada de código Rust ou mecanismo novo. A maior parte do repositório é conteúdo de skills em Markdown, fora do escopo.
- Já no plano: não

✓ API FastAPI com pipeline jurídico N1-N8 executado em background e retomada após decisão humana (HiTL) — `prudentia-app/backend/api/main.py` · `executar`
✓ Cálculo determinístico de prazo processual (data fatal) por catálogo de atos, sem LLM — `prudentia-app/backend/api/main.py` · `calcular_prazo_ato`
✓ Scheduler APScheduler com jobs cron para monitoramento de DJe, alertas de prazo e atualização semanal de jurisprudência via DataJud — `prudentia-app/backend/scheduler.py` · `monitorar_dje`
✓ Schema Pydantic central de peça jurídica com validadores de confiança, condição de refutação e aprovação HiTL obrigatória antes de protocolar — `prudentia-app/backend/schemas.py` · `AnaliseJuridica`
✓ Configuração central com validação de obrigatórios e resumo sem segredos para logs — `prudentia-app/backend/config.py` · `resumo_seguro`
✓ Gate de regressão de benchmark que falha o build se a taxa cair além de limiar — `prudentia-app/scripts/benchmark_gate.py` · `verificar_regressao`
✗ Regras e comandos para agentes Claude em arquivos de configuração, além de enorme volume de skills jurídico-contábeis em Markdown (conteúdo, não código) — `CLAUDE.md` · `CLAUDE.md`

### waza-ari/fastapi-keycloak-middleware — descartar

- Código: 53 arquivos, 29 KB; linguagens: py 22 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Valida token JWT contra o key set do realm com cache e refresh limitado por intervalo — `fastapi_keycloak_middleware/jwks.py` · `KeySetCache`
✓ Autentica conexões Starlette extraindo o token do header Authorization ou de cookie para websockets — `fastapi_keycloak_middleware/keycloak_backend.py` · `KeycloakBackend`
✓ Middleware ASGI que injeta user, auth e auth_context no scope e responde 401 com desafio RFC 6750 — `fastapi_keycloak_middleware/middleware.py` · `KeycloakMiddleware`
✓ Lê claims com caminho por pontos, dando precedência a chaves literais que contêm pontos — `fastapi_keycloak_middleware/claims.py` · `get_claim`
✓ Distingue principal de serviço de usuário via detector e mapeadores configuráveis — `fastapi_keycloak_middleware/keycloak_backend.py` · `PrincipalMapper`
✓ Mapeia scopes do token para permissões da aplicação — `fastapi_keycloak_middleware/middleware.py` · `ScopeMapper`
✓ Representação padrão de usuário autenticado com nome e identidade — `fastapi_keycloak_middleware/fast_api_user.py` · `FastApiUser`
✓ Aceita requisições excluídas por regras de padrão antes de autenticar — `fastapi_keycloak_middleware/middleware.py` · `ExcludeRule`

### withoutboats/heck — descartar

- Código: 18 arquivos, 24 KB; linguagens: rs 9 arq.; licença detectada: sem arquivo de licença (modelo: Dupla MIT OR Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE na raiz))
- Serve ao zylos: nada
- Já no plano: não

✓ Núcleo da biblioteca é uma função única que segmenta strings em palavras por fronteiras Unicode e aplica um transformador por caso, com enum tri-estado de modo de palavra — `src/lib.rs` · `transform`
✓ Conversão para snake_case implementada como trait sobre str via wrapper Display — `src/snake.rs` · `ToSnakeCase`
✓ Conversão para kebab-case com trait e wrapper Display, com testes cobrindo Unicode (grego, árabe, japonês) — `src/kebab.rs` · `AsKebabCase`
✓ Alias brincalhão do caso shouty snake exposto como trait separado que delega à implementação real — `src/shouty_snake.rs` · `ToShoutySnekCase`
✓ lowerCamelCase implementado capitalizando cada palavra após a primeira, usando helpers compartilhados do lib.rs — `src/lower_camel.rs` · `ToLowerCamelCase`
✓ Função auxiliar de capitalização com tratamento Unicode correto do primeiro caractere — `src/lib.rs` · `capitalize`
✓ Crate é no_std com alloc, sem unsafe, e tem 9 arquivos Rust de casos distintos (title, train, shouty_kebab, upper_camel etc.) — `src/lib.rs` · `WordMode`

### xiph/ogg — descartar

- Código: 125 arquivos, 132 KB; linguagens: h 3 arq., c 2 arq., sh 1 arq.; licença detectada: COPYING: Copyright (c) 2002, Xiph.org Foundation  (modelo: BSD (Copyright 2002, Xiph.org Foundation))
- Serve ao zylos: nada
- Já no plano: não

✓ Empacota palavras de tamanho variável em fluxo de octetos, LSB-first, com variantes MSB (oggpackB) — `src/bitwise.c` · `oggpack_write`
✓ Leitura de bits sem avançar ponteiro com detecção de overflow — `src/bitwise.c` · `oggpack_look`
✓ Tabela CRC pré-computada 8x256 usada para checksum de página — `src/crctable.h` · `crc_lookup`
✓ Codifica pacotes crus em stream Ogg enquadrado e decodifica de volta, com CRC de página — `src/framing.c` · `ogg_page_checksum_set`
✓ Expansão de buffer de corpo e de lacing com checagem de overflow de LONG_MAX — `src/framing.c` · `_os_body_expand`
✓ Define structs do bitstream: página, pacote, estado de stream e estado de sincronização — `include/ogg/ogg.h` · `ogg_stream_state`
✓ Tipos portáveis de inteiros por plataforma (Windows, macOS, Haiku, OS/2 etc.) — `include/ogg/os_types.h` · `ogg_int64_t`
✓ Estado de sincronização para demuxar páginas a partir de bytes brutos — `include/ogg/ogg.h` · `ogg_sync_state`

### ywalia01/dune-api — descartar

- Código: 12 arquivos, 71 KB; linguagens: js 8 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express com CORS liberado e duas rotas GET que delegam para o carregador de artigos — `server.js` · `app.get`
✓ Sorteia N itens sem repetição de uma lista escolhida por tipo (quotes, books, movies, series, stories, comics) via switch — `loaders/getArticle.js` · `getRandom`
✓ Retorna item por índice (id - 1) com clamp para o primeiro/último elemento de cada lista — `loaders/getArticle.js` · `getArticle`
✓ Modelos são apenas arrays exportados via module.exports com objetos literais (título, ano, autor, wiki_url) — `models/books.js` · `module.exports`
✓ Arquivo de citações é um grande array estático de ~57829 bytes com objetos id/quote — `models/quotes.js` · `module.exports`
✓ Lista de filmes com apenas dois objetos literais (1984 e 2021) — `models/movies.js` · `module.exports`
✓ Conexão com MongoDB e mongoose totalmente comentada no servidor; nada de persistência ativa — `server.js` · `app.listen`

### zakarumych/allocator-api2 — descartar

- Código: 23 arquivos, 244 KB; linguagens: rs 15 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT/Apache-2.0 (LICENSE-MIT e LICENSE-APACHE presentes; sem arquivo LICENSE unificado))
- Serve ao zylos: nada
- Já no plano: não

✓ Define uma trait `Allocator` replicando a API de alocação do Rust nightly (allocate, grow, deallocate) para uso em estável — `src/alloc/mod.rs` · `Allocator`
✓ Fornece um `Vec<T, A>` genérico sobre alocador, reimplementado a partir do código do std — `src/vec/mod.rs` · `Vec`
✓ Fornece `Box<T, ?Sized, A>` com métodos `new_in`, `try_new`, `new_uninit`, parametrizado por alocador — `src/boxed.rs` · `Box`
✓ Implementa `RawVec`, utilitário de baixo nível para construir coleções com alocador customizado — `src/raw_vec.rs` · `RawVec`
✓ Macro `vec!` com sintaxe estendida `vec![in $alloc; ...]` para criar vetores em alocador específico — `src/macros.rs` · `vec`
✓ Trait de extensão de fatias com `to_vec_in` e `repeat` parametrizados por alocador — `src/slice.rs` · `SliceExt`
✓ Macro `unsize_box!` para converter `Box<T>` em `Box<dyn Trait>` em estável — `src/lib.rs` · `unsize_box`
✓ Crate `no_std` opcional com features `alloc`/`std`, sem qualquer componente de rede, agente ou persistência — `src/lib.rs` · `SliceExt`

### zeit/ms — descartar

- Código: 23 arquivos, 1 KB; linguagens: ts 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O projeto é uma biblioteca TypeScript de utilidade única, configurada para testes com ts-jest e exigência de 100% de cobertura — `jest.config.ts` · `Config`
✓ A configuração de testes cobre apenas arquivos em `**/src/**/*.test.ts`, confirmando que o código é um módulo pequeno de src — `jest.config.ts` · `config`
✓ Exige cobertura total (branches, functions, lines, statements em 100%), típico de biblioteca de uma função — `jest.config.ts` · `coverageThreshold`
✓ Não há código Rust, gateway, agentes, MCP nem qualquer componente relacionado ao domínio do zylos; só 4 arquivos ts e a infraestrutura de pacote npm (pnpm, tsdown, biome) — `jest.config.ts` · `ts-jest`

### zoom/api-v1 — descartar

- Código: 161 arquivos, 22 KB; linguagens: js 11 arq., rb 2 arq., sh 1 arq.; licença detectada: LICENSE.md: # Zoom Video Communications - Mobile RTC Stack and Desktop SDK LICENSE AGREEMENT  (modelo: Licença proprietária da Zoom Video Communications (LICENSE.md))
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um gerador de site de documentação com Middleman/Slate, configurado para a API do Zoom (api.zoom.us/v1) — `config.rb` · `config[:api_host]`
✓ Extensão Ruby que só altera a renderização de blocos de código com abas de linguagem na documentação — `lib/multilang.rb` · `Multilang`
✓ Script genérico de deploy para branch gh-pages, sem relação com agentes — `deploy.sh` · `incremental_deploy`
✓ JavaScript de UI da documentação (busca com lunr.js, TOC, abas de linguagem), código de frontend de docs — `source/javascripts/app/_search.js` · `populate`
✗ Arquivos .erb que descrevem endpoints REST do Zoom (meeting, user, webinar etc.), só documentação — `source/includes/core/meeting/_create.md.erb` · `_create.md.erb`
✗ Licença proprietária da Zoom (Mobile RTC Stack and Desktop SDK License Agreement), não é open source — `LICENSE.md` · `LICENSE.md`

### zoom/server-to-server-python-sample — descartar

- Código: 10 arquivos, 13 KB; linguagens: py 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Aplicação Flask que registra blueprints de reuniões, usuários e webinars e injeta o token OAuth num hook before_request via contexto g — `app.py` · `before_request`
✓ CRUD completo de reuniões do Zoom: GET, POST, PATCH e DELETE de /meetings e listagem de participantes de reuniões passadas — `routes/meetings.py` · `get_meeting`
✓ CRUD de usuários do Zoom, incluindo criação e atualização de configurações de usuário — `routes/users.py` · `patch_user_settings`
✓ CRUD de webinars do Zoom, incluindo listagem de painelistas — `routes/webinars.py` · `get_webinar_panelists`
✓ Obtenção e cache de token Server-to-Server OAuth do Zoom (credenciais client em Base64, grant account_credentials, cache com expiração por tempo) — `utils/zoom_token.py` · `get_token`
✓ Credenciais lidas de variáveis de ambiente via dotenv, com segredos fora do código — `.env.example` · `ZOOM_CLIENT_SECRET`
✓ Bug no código: criação de webinar usa a string literal 'user_id' em vez do parâmetro na URL — `routes/webinars.py` · `post_webinar`
✗ Projeto de 10 arquivos, ~13 KB, apenas 5 arquivos Python de exemplo com tratamento de erro genérico repetido, sem testes nem abstração reaproveitável — `requirements.txt` · `flask`

### spacex/spacex-api — indisponível

repositório inexistente ou privado

### wrightlab1/zoommailapi — indisponível

repositório inexistente ou privado
