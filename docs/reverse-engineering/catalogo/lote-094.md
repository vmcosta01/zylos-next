# Catálogo — lote 094

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 1 · descartar 13 · indisponível 36 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [peternator7/strum](https://github.com/peternator7/strum) | garimpar | Biblioteca Rust madura e pequena de macros derive para enums (string, iter, contagem, discriminantes); útil como dependência de qualidade, não como fonte de mecanismos de agentes. |
| 2 | [hyperium/http-body](https://github.com/hyperium/http-body) | descartar | Biblioteca utilitária genérica de corpo HTTP em streaming (trait Body + combinadores); não traz mecanismo específico para agentes de IA e o plano do zylos já trata HTTP via tower-http/gateway sem depender de nada daqui. |
| 3 | [impallari/libre-baskerville](https://github.com/impallari/libre-baskerville) | descartar | Repositório de uma fonte tipográfica (Libre Baskerville): só arquivos binários de fonte, glifos UFO e imagens, sem nenhum código de programação relevante ao zylos. |
| 4 | [jhpratt/deranged](https://github.com/jhpratt/deranged) | descartar | Biblioteca utilitária de inteiros com faixa em Rust, sem qualquer relação com agentes de IA, gateway, ferramentas ou protocolos do zylos. |
| 5 | [jhpratt/num-conv](https://github.com/jhpratt/num-conv) | descartar | Crate minúsculo de utilitários de conversão inteira (widen/truncate), sem qualquer relação com agentes, gateway, MCP ou qualquer área do zylos. |
| 6 | [johannesdwicahyo/wokku](https://github.com/johannesdwicahyo/wokku) | descartar | PaaS de deploy em Ruby/Go (estilo Dokku com agente de host), sem qualquer relação com agentes de IA em Rust do zylos; código real, mas fora de escopo. |
| 7 | [knowledgepa3/gia-chief-of-staff](https://github.com/knowledgepa3/gia-chief-of-staff) | descartar | Não há nenhum código: só 4 arquivos (plugin.json, LICENSE, README e um SKILL.md em markdown), 0 KB de código, nada executável ou reaproveitável. |
| 8 | [kornelski/rust_urlencoding](https://github.com/kornelski/rust_urlencoding) | descartar | Utilitário minúsculo e maduro de encode/decode percentual (URL), mecanismo trivial que não adiciona nada ao plano e pode ser substituído por dependência direta se um dia fizer falta. |
| 9 | [markedjs/marked](https://github.com/markedjs/marked) | descartar | Parser Markdown→HTML maduro em TypeScript, sem relação com agentes de IA nem mecanismo ausente no plano; Rust não precisa dele como código, e a cobertura de Markdown já é trivial com crates existentes. |
| 10 | [naokami3/ai_dotfiles](https://github.com/naokami3/ai_dotfiles) | descartar | Pacote de skills/prompts para Claude Code em japonês com alguns scripts Python/Ruby de apoio (análise de uso de sessão, checagem de links, detectores heurísticos); não é Rust nem código de infraestrutura de agentes, e a raiz não tem licença. |
| 11 | [polyfill-rs/once_cell_polyfill](https://github.com/polyfill-rs/once_cell_polyfill) | descartar | É apenas um polyfill mínimo de OnceCell/OnceLock sobre a crate once_cell para MSRV antigos; a std já tem OnceLock e o zylos não usa MSRV antigo. |
| 12 | [rust-lang/jobserver-rs](https://github.com/rust-lang/jobserver-rs) | descartar | Biblioteca madura e específica de limitação de paralelismo entre processos (jobserver do GNU make), sem relação com agentes de IA; o plano do zylos não tem lacuna que ela cubra. |
| 13 | [rust-openssl/rust-openssl](https://github.com/rust-openssl/rust-openssl) | descartar | Biblioteca madura de bindings TLS/criptografia ao OpenSSL, sem relação com agentes de IA; o zylos já usa deps equivalentes via cargo deny e não precisa de bindings próprios. |
| 14 | [rustcrypto/traits](https://github.com/rustcrypto/traits) | descartar | É apenas a camada de traits da RustCrypto (definições de interfaces sem implementações), não um mecanismo aplicável a agentes de IA; o plano não tem lacuna que isso cubra. |
| 15 | [hoarchi/vibekanban](https://github.com/hoarchi/vibekanban) | indisponível | repositório inexistente ou privado |
| 16 | [ionexenergy/ionex-e-bill](https://github.com/ionexenergy/ionex-e-bill) | indisponível | repositório inexistente ou privado |
| 17 | [janedev/code-review-assistant](https://github.com/janedev/code-review-assistant) | indisponível | repositório inexistente ou privado |
| 18 | [jarvis/openjarvis](https://github.com/jarvis/openjarvis) | indisponível | repositório inexistente ou privado |
| 19 | [jb-engine/cp-theme-backend](https://github.com/jb-engine/cp-theme-backend) | indisponível | repositório inexistente ou privado |
| 20 | [karpathy/442a6bf555914893e9891c11519de94f](https://github.com/karpathy/442a6bf555914893e9891c11519de94f) | indisponível | repositório inexistente ou privado |
| 21 | [karpathy/autoresea](https://github.com/karpathy/autoresea) | indisponível | repositório inexistente ou privado |
| 22 | [khakiskech/khakisketcher](https://github.com/khakiskech/khakisketcher) | indisponível | repositório inexistente ou privado |
| 23 | [langchain-ai/langgraph-studio](https://github.com/langchain-ai/langgraph-studio) | indisponível | repositório inexistente ou privado |
| 24 | [lego-sudo/personal-council](https://github.com/lego-sudo/personal-council) | indisponível | repositório inexistente ou privado |
| 25 | [lithos-ai/motus](https://github.com/lithos-ai/motus) | indisponível | repositório inexistente ou privado |
| 26 | [llama/llama_index](https://github.com/llama/llama_index) | indisponível | repositório inexistente ou privado |
| 27 | [minedojo/voya](https://github.com/minedojo/voya) | indisponível | repositório inexistente ou privado |
| 28 | [mobetta8/eve](https://github.com/mobetta8/eve) | indisponível | repositório inexistente ou privado |
| 29 | [nickreese/nickreese.github.io](https://github.com/nickreese/nickreese.github.io) | indisponível | repositório inexistente ou privado |
| 30 | [nickytonline/npm-shai-hulud-scanner](https://github.com/nickytonline/npm-shai-hulud-scanner) | indisponível | repositório inexistente ou privado |
| 31 | [nicobailon/compound-engineering](https://github.com/nicobailon/compound-engineering) | indisponível | repositório inexistente ou privado |
| 32 | [nntrivi2001/wordsmith](https://github.com/nntrivi2001/wordsmith) | indisponível | repositório inexistente ou privado |
| 33 | [noahshinn024/reflexion](https://github.com/noahshinn024/reflexion) | indisponível | repositório inexistente ou privado |
| 34 | [obra/elements-of-style](https://github.com/obra/elements-of-style) | indisponível | repositório inexistente ou privado |
| 35 | [obra/simple-greeter](https://github.com/obra/simple-greeter) | indisponível | repositório inexistente ou privado |
| 36 | [omarvii/claude-alloy](https://github.com/omarvii/claude-alloy) | indisponível | repositório inexistente ou privado |
| 37 | [org/backend](https://github.com/org/backend) | indisponível | repositório inexistente ou privado |
| 38 | [org/myproject](https://github.com/org/myproject) | indisponível | repositório inexistente ou privado |
| 39 | [org028658/thesecondbrain](https://github.com/org028658/thesecondbrain) | indisponível | repositório inexistente ou privado |
| 40 | [owner/repo](https://github.com/owner/repo) | indisponível | repositório inexistente ou privado |
| 41 | [packages/harness](https://github.com/packages/harness) | indisponível | repositório inexistente ou privado |
| 42 | [presidio-analyzer/presidio](https://github.com/presidio-analyzer/presidio) | indisponível | repositório inexistente ou privado |
| 43 | [privacy-tech-lab/gdpr-validator](https://github.com/privacy-tech-lab/gdpr-validator) | indisponível | repositório inexistente ou privado |
| 44 | [project/repo](https://github.com/project/repo) | indisponível | repositório inexistente ou privado |
| 45 | [qwen/qwen3.6-35b-a3b](https://github.com/qwen/qwen3.6-35b-a3b) | indisponível | repositório inexistente ou privado |
| 46 | [rdmurugan/sabhaos](https://github.com/rdmurugan/sabhaos) | indisponível | repositório inexistente ou privado |
| 47 | [rjspence3/claude-code-toolkitfor](https://github.com/rjspence3/claude-code-toolkitfor) | indisponível | repositório inexistente ou privado |
| 48 | [robzilla1738/htmlshop](https://github.com/robzilla1738/htmlshop) | indisponível | repositório inexistente ou privado |
| 49 | [rohan27/youtube](https://github.com/rohan27/youtube) | indisponível | repositório inexistente ou privado |
| 50 | [sakeh0017/thesis-polish](https://github.com/sakeh0017/thesis-polish) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### peternator7/strum — garimpar

- Código: 65 arquivos, 49 KB; linguagens: rs 29 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Poderia ser dependência direta dos crates do zylos para serialização de enums de ferramentas, perfis e estados (EnumString/VariantNames/EnumMessage) — não é componente a assimilar, apenas biblioteca de apoio madura e MIT. Nada do plano depende de seu código interno.
- Já no plano: não

✓ Crate de traits para enums com suporte a no_std e feature derive que reexporta as macros — `strum/src/lib.rs` · `IntoEnumIterator`
✓ Macro derive que implementa FromStr para enums com atributos serialize, ascii_case_insensitive, default e parse_err_ty — `strum_macros/src/lib.rs` · `from_string`
✓ Macro derive que gera constante VARIANTS com nomes das variantes respeitando serialize_all — `strum_macros/src/lib.rs` · `variant_names`
✓ Macro derive que adiciona fatia estática com todas as variantes (só enums de variantes unit) — `strum_macros/src/lib.rs` · `static_variants_array`
✓ Trait que associa mensagens e documentação a variantes de enum via atributos — `strum/src/lib.rs` · `EnumMessage`
✓ Trait com propriedades extras (str, int, bool) por variante — `strum/src/lib.rs` · `EnumProperty`
✓ Enum de erro de parse de variante não encontrada — `strum/src/lib.rs` · `ParseError`
✓ Helpers do gerador de código proc-macro com tratamento de erros e case styles — `strum_macros/src/helpers/mod.rs` · `non_enum_error`

### hyperium/http-body — descartar

- Código: 39 arquivos, 40 KB; linguagens: rs 26 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é infraestrutura padrão de ecossistema HTTP (usada por hyper/axum, que o gateway provavelmente já puxa transitivamente), não um mecanismo de agentes. No máximo seria dependência indireta de streaming de respostas do gateway/SSE.
- Já no plano: não

✓ Define a trait de corpo HTTP em streaming com poll_frame, is_end_stream e size_hint, incluindo implementações para Request, Response, String, Box e Pin — `http-body/src/lib.rs` · `Body`
✓ Trait de extensão com combinadores como map_frame, map_err, boxed, collect, chain, fuse e with_trailers — `http-body-util/src/lib.rs` · `BodyExt`
✓ Body construído sobre mpsc/oneshot do tokio, com Sender que envia frames, trailers e aborta com erro — `http-body-util/src/channel.rs` · `Channel`
✓ Coleta todos os frames DATA e trailers num buffer agregável até Bytes — `http-body-util/src/collected.rs` · `Collected`
✓ Sum type que implementa Body para dois tipos de corpo possíveis com projeção manual de pin — `http-body-util/src/either.rs` · `Either`
✓ Body com tamanho máximo que serve para limitar respostas recebidas — `http-body-util/src/limited.rs` · `Limited`
✓ Body que sempre devolve erro, pensado para testar tratamento de falhas — `http-body-util/src/error.rs` · `ErrorBody`
✓ Crate núcleo é só trait, Frame e SizeHint; os utilitários ficam no http-body-util separado — `http-body/src/frame.rs` · `Frame`

### impallari/libre-baskerville — descartar

- Código: 1511 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (apenas OFL.txt para as fontes))
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório contém apenas binários de fontes OTF/TTF/woff2, sem bytes de código em nenhuma linguagem de programação — `fonts/otf/LibreBaskerville-Regular.otf` · `LibreBaskerville-Regular`
✗ Arquivos de fonte em formato web (woff2), incluindo versões variáveis com eixo de peso [wght] — `fonts/webfonts/LibreBaskerville[wght].woff2` · `LibreBaskerville`
✗ Arquivos de glifos em formato UFO (pontos de contorno da fonte), que são dados de design vetorial, não código executável — `legacy/version-1.000 - Initial Release/src/UFOs/LibreBaskerville-Bold.ufo/glyphs/A_.glif` · `A_`
✗ Definições de recursos OpenType (.fea) para ligaduras e alternação estilística, linguagem específica de fontes e sem relação com agentes — `legacy/version-1.000 - Initial Release/src/UFOs/LibreBaskerville-Bold.ufo/features.fea` · `features.fea`
✗ Metadados do pacote de fonte (DESCRIPTION.en_us.html), indicando distribuição como asset tipográfico — `DESCRIPTION.en_us.html` · `DESCRIPTION.en_us.html`
✗ Log de alterações específico de fontes (FONTLOG.txt) e histórico de versões em pasta legacy — `FONTLOG.txt` · `FONTLOG.txt`
✗ Nenhuma licença de código detectada no resumo; o padrão para fontes assim é OFL.txt (SIL Open Font License), mas não há arquivo de licença de software — `OFL.txt` · `OFL.txt`
✗ Estrutura sem nenhum arquivo Rust, JavaScript, Python ou de build (sem Cargo.toml, package.json, Makefile), confirmada pela árvore — `README.md` · `README.md`

### jhpratt/deranged — descartar

- Código: 25 arquivos, 135 KB; linguagens: rs 7 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-Apache presentes; sem arquivo LICENSE único))
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca no_std que define inteiros com faixa em tempo de compilação via tipos genéricos const MIN/MAX — `deranged/src/lib.rs` · `RangedI8`
✓ Tipos opcionais de inteiro com faixa que usam o valor do nicho para evitar o custo de Option — `deranged/src/lib.rs` · `OptionRangedU8`
✓ Procedural macros int! e opt_int! geram o tipo de faixa a partir de literais min,max — `deranged-macros/src/lib.rs` · `int`
✓ Operações aritméticas verificadas e não verificadas com const generics (checked_add, unchecked_add, checked_rem etc.) — `deranged/src/tests.rs` · `checked_add`
✓ Conversões de faixa verificadas em tempo de compilação entre tipos com intervalos diferentes — `deranged/src/tests.rs` · `test_ranged_conversion`
✓ Wrapper interno que garante invariantes de construção segura em blocos unsafe — `deranged/src/unsafe_wrapper.rs` · `Unsafe`
✓ Parse de inteiro em radix com erros espelhando IntErrorKind da std — `deranged/src/lib.rs` · `ParseIntError`
✗ Procedural macro que escolhe o menor tipo primitivo capaz de guardar o intervalo informado — `deranged-macros/src/ty.rs` · `Type::from_min_max`

### jhpratt/num-conv — descartar

- Código: 12 arquivos, 10 KB; linguagens: rs 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-Apache na árvore))
- Serve ao zylos: nada
- Já no plano: não

✓ Crate `no_std` que converte entre tipos inteiros sem `as`, com traits de extensão para turbofish — `src/lib.rs` · `prelude`
✓ Trait `Widen` que amplia inteiro para tipo igual ou maior preservando o valor — `src/lib.rs` · `Widen`
✓ Trait `Truncate` com três variantes: preserva bits menos significativos, satura ou retorna `Option` — `src/lib.rs` · `Truncate`
✓ Variantes de truncamento implementadas via macros com verificação de tamanho em tempo de compilação (`assert!` sobre `size_of`) — `src/lib.rs` · `saturating_truncate`
✓ Trait antigo `Extend` deprecado desde 0.2.2 em favor de `Widen` — `src/lib.rs` · `Extend`
✓ Nota de que a funcionalidade está sendo promovida à biblioteca padrão do Rust (issue rust-lang/rust#154330) — `src/lib.rs` · `checked_truncate`
✗ Licença dupla MIT/Apache-2.0 presente na árvore, apesar de o resumo apontar ausência de arquivo de licença — `LICENSE-MIT` · `WidenTarget`

### johannesdwicahyo/wokku — descartar

- Código: 2125 arquivos, 35 KB; linguagens: rb 575 arq., js 62 arq., go 36 arq., sh 2 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Agente de host em Go que faz dial-out, envia heartbeat a cada 15s e recebe IDs de builds/operações pendentes na resposta — `wokkud/main.go` · `beat`
✓ Motor stack.run que executa comando em container Swarm como replicated-job, com timeout, coleta de logs e remoção garantida do serviço — `wokkud/internal/lifecycle/run.go` · `RunOnce`
✓ Gerenciador de config do Caddy fail-static: escreve em tmp, valida, aplica via admin /load e mantém última config boa — `wokkud/internal/router/router.go` · `Sync`
✓ Modelo Rails de servidor com heartbeat, cifragem de chave SSH, digest SHA-256 do token de ingest e fan-out de tarefas Swarm por app — `app/models/server.rb` · `record_heartbeat!`
✓ Rails Engine que carrega migrations, assets e view paths do produto open-source no app hospedeiro — `lib/wokku/engine.rb` · `Engine`
✓ Servidor Git SSH apenas esqueleto: aceita conexões TCP e fecha, com placeholder para sshd/AuthorizedKeysCommand — `app/services/git/server.rb` · `handle_connection`
✓ Lazy-loading de controllers Stimulus para reduzir requests iniciais da UI — `app/javascript/controllers/index.js` · `lazyLoadControllersFrom`

### knowledgepa3/gia-chief-of-staff — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore contém apenas 4 arquivos, todos de documentação/metadados, sem nenhuma linguagem de código detectada (0 bytes de código) — `README.md` · `(nenhum símbolo — nenhum arquivo de código encontrado)`
✗ Único artefato de conteúdo é uma skill em markdown ('ops-check'), formato de prompt/documento, não código — `skills/ops-check/SKILL.md` · `SKILL.md`
✗ Manifesto de plugin do Claude (plugin.json), sem implementação — `.claude-plugin/plugin.json` · `plugin.json`
✗ Nenhum arquivo .rs, .ts, .py ou similar na árvore; seção de trechos de código está vazia — `LICENSE` · `(nenhum símbolo)`

### kornelski/rust_urlencoding — descartar

- Código: 8 arquivos, 15 KB; linguagens: rs 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Codifica strings percent-encoding retornando Cow para evitar alocação desnecessária — `src/enc.rs` · `encode`
✓ Codifica bytes arbitrários sem assumir UTF-8, com fast path ASCII que evita realocação — `src/enc.rs` · `encode_binary`
✓ Decodifica percent-encoding preservando bytes inválidos e '+' literal — `src/dec.rs` · `decode_binary`
✓ Decodifica assumindo UTF-8 e devolve erro FromUtf8Error em sequência inválida — `src/dec.rs` · `decode`
✓ Tipo wrapper que implementa Display codificando em voo, sem alocar — `src/enc.rs` · `Encoded`
✓ Escrita incremental para writer/sem alocação via append_to — `src/enc.rs` · `encode_into`
✓ Benchmarks dedicados de encode/decode — `benches/bench.rs` · `bench_enc_chg_long`
✓ Testes cobrindo casos-limite de hex inválido, %00 e exemplos WHATWG — `src/lib.rs` · `whatwg_examples`

### markedjs/marked — descartar

- Código: 737 arquivos, 71 KB; linguagens: ts 13 arq., js 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente como código (é JS/TS, e o plano não tem fase de renderização Markdown). Como referência de testes, o par md/html de test/specs/new/ poderia virar fixture para um futuro crate de renderização Markdown em Rust, mas isso não está no índice.
- Já no plano: não

✓ Lexer de blocos que tokeniza Markdown fonte em tokens (fences, heading, list, table, blockquote etc.) com guarda contra laço infinito — `src/Lexer.ts` · `_Lexer`
✓ Parser que percorre tokens e despacha para renderer por tipo (heading, code, table, list, link...), suportando renderers de extensão — `src/Parser.ts` · `_Parser`
✓ Sistema de extensões que mescla tokenizers, renderers e hooks customizados numa instância com fallback se a extensão retornar false — `src/Instance.ts` · `Marked`
✓ Hooks de pipeline preprocess/postprocess/processAllTokens/emStrongMask, com suporte assíncrono — `src/Hooks.ts` · `_Hooks`
✓ Renderer que gera HTML com escape de entidades e limpeza de URL (proteção contra XSS em href) — `src/Renderer.ts` · `_Renderer`
✓ CLI Node que lê arquivos/stdin, aceita --tokens para sair a árvore de tokens em JSON e carrega arquivo de config que registra extensões — `bin/main.js` · `main`
✗ Suite de testes de especificação GFM/CommonMark com pares markdown/html (ex.: gfm.0.29, commonmark.0.31.2) — `test/run-spec-tests.js` · `runSpecTests`

### naokami3/ai_dotfiles — descartar

- Código: 88 arquivos, 79 KB; linguagens: py 13 arq., sh 2 arq., rb 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (apenas LICENSEs por plugin))
- Serve ao zylos: Nada como código: é Rust-irrelevante e dependente do formato de sessão do Claude Code. No máximo, a ideia de medir custo/uso por sessão e a classificação de turnos por ferramenta toca vagamente os itens 37.7 e 34.22 do plano, mas a implementação aqui não é reaproveitável.
- Já no plano: não

✓ Script que lê os JSONL de sessão do Claude Code (~/.claude/projects) e agrega custo por modelo, com cache read/write e simulação de delegação a subagente — `tools/session-usage/analyze.py` · `parse_session`
✓ Verificador de links e âncoras de documentação Markdown/HTML que sai não-zero em link quebrado — `plugins/doc-authoring-skills/skills/review-docs/scripts/check-doc-links.py` · `gh_anchor`
✓ Detector heurístico em Ruby de sinais de código (ações longas de controller, chamadas de persistência, branches de case, useState) que emite JSON Lines sem classificar — `plugins/pattern-radar/skills/pattern-radar/scripts/detect.rb` · `emit`
✓ Utilitários compartilhados do inventário de features, incluindo glob→regex próprio e extração de outline multi-linguagem por regex — `plugins/system-inventory-ja/skills/build-feature-inventory/scripts/_common.py` · `outline_lines`
✓ Escritor mínimo de .xlsx usando só a biblioteca padrão (SpreadsheetML em zip) — `plugins/system-inventory-ja/skills/build-feature-inventory/scripts/_xlsx.py` · `write_xlsx`
✓ Script bash que calcula o próximo número de ADR com zero-padding, evitando interpretação octal — `plugins/doc-authoring-skills/skills/write-adr/scripts/next-adr-number.sh` · `adr_dir`
✗ A maior parte do repositório é SKILL.md/agentes .md (prompts), não código executável — `plugins/claude-dev-orchestration-ja/skills/design-implement-review/SKILL.md` · `SKILL.md`

### polyfill-rs/once_cell_polyfill — descartar

- Código: 24 arquivos, 1 KB; linguagens: rs 2 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (LICENSE-MIT e LICENSE-APACHE presentes))
- Serve ao zylos: nada
- Já no plano: não

✓ Crate documentada como polyfill de OnceCell para MSRVs antigos — `src/lib.rs` · `ReadmeDoctests`
✓ OnceLock é um newtype fino sobre once_cell::sync::OnceCell, sem lógica própria — `src/sync/mod.rs` · `OnceLock`
✓ Só repassa métodos padrão (get, set, get_or_init, take, into_inner) — `src/sync/mod.rs` · `get_or_init`
✓ Implementa From<T> trivialmente delegando — `src/sync/mod.rs` · `from`
✓ Código total minúsculo: apenas 2 arquivos Rust (~1 KB) em um repositório de 24 arquivos, o resto é tooling de CI — `.github/workflows/ci.yml` · `ci`
✗ Dupla licença MIT/Apache no repositório, mas o resumo reporta 'sem arquivo de licença' no metadado principal — `LICENSE-MIT` · `LICENSE-MIT`

### rust-lang/jobserver-rs — descartar

- Código: 19 arquivos, 63 KB; linguagens: rs 5 arq.; licença detectada: sem arquivo de licença (modelo: dual LICENSE-APACHE / LICENSE-MIT (sem arquivo LICENSE único))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa o protocolo jobserver do GNU make como semáforo entre processos, com cliente herdado de variáveis de ambiente (CARGO_MAKEFLAGS, MAKEFLAGS, MFLAGS) — `src/lib.rs` · `Client::from_env_ext`
✓ Adquire tokens de paralelismo de forma bloqueante, com tratamento de interrupção (EINTR) via poll — `src/unix.rs` · `acquire_allow_interrupts`
✓ Tenta aquisição não bloqueante, retornando None quando não há token disponível — `src/unix.rs` · `try_acquire`
✓ No Windows usa semáforos nomeados do kernel32 (CreateSemaphoreA/OpenSemaphoreA) para compartilhar o limite entre processos — `src/windows.rs` · `CreateSemaphoreA`
✓ No WASM/ossem fallback usa um contador em memória com Mutex/Condvar, sem suporte a herança entre processos — `src/wasm.rs` · `Inner`
✓ Permite configurar um processo filho (Command) para herdar o jobserver — `src/lib.rs` · `configure`
✓ Thread auxiliar dedicada para repassar tokens adquiridos a um callback — `src/wasm.rs` · `spawn_helper`
✓ Erro tipado e não exaustivo detalhando por que a herança do jobserver falhou — `src/error.rs` · `FromEnvErrorKind`

### rust-openssl/rust-openssl — descartar

- Código: 211 arquivos, 275 KB; linguagens: rs 130 arq.; licença detectada: sem arquivo de licença (modelo: MIT/Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE em openssl/, openssl-sys/, openssl-errors/, openssl-macros/; sem LICENSE na raiz))
- Serve ao zylos: nada
- Já no plano: não

✓ Fornece interface segura ao OpenSSL com SSL/TLS cliente e servidor (SslConnector/SslAcceptor) sobre TcpStream — `openssl/src/ssl/mod.rs` · `SslConnector`
✓ Empacota bindings cru (FFI) do OpenSSL/LibreSSL/BoringSSL/AWS-LC com detecção de versão em build script — `openssl-sys/src/lib.rs` · `init`
✓ Wrappers de alto nível para certificados X.509, incluindo builder e verificação de cadeia — `openssl/src/x509/mod.rs` · `X509StoreContext`
✓ Permite que terceiros registrem bibliotecas de erro no OpenSSL e empilhem erros com macros — `openssl-errors/src/lib.rs` · `put_error`
✓ Procedural macro de documentação que liga funções Rust às páginas de manual do OpenSSL — `openssl-macros/src/lib.rs` · `corresponds`
✓ Suporte a build vendido do OpenSSL e detecção automática (Homebrew, vcpkg, pkg-config) documentada no crate principal — `openssl/src/lib.rs` · `cvt`
✗ Gera bindings por bindgen ou versões manuais escritas à mão para cada módulo do OpenSSL — `openssl-sys/src/handwritten/mod.rs` · `handwritten`

### rustcrypto/traits — descartar

- Código: 163 arquivos, 57 KB; linguagens: rs 69 arq.; licença detectada: sem arquivo de licença (modelo: Sem arquivo de licença na raiz; subcrates têm LICENSE-APACHE e LICENSE-MIT (Apache-2.0 OU MIT))
- Serve ao zylos: Nada diretamente: são traits de criptografia para implementadores de algoritmos, não para gateway de modelos, sandbox, memória/RAG ou coordenação de agentes. Indiretamente, dependências como aead/digest já podem ser usadas via crates prontos para cifrar cofre de chaves, o que não justifica garimpar este repositório.
- Já no plano: não

✓ Define traits de criptografia autenticada (AEAD) com cifragem/decifragem e tags, sem implementações concretas — `aead/src/lib.rs` · `AeadInOut`
✓ Expõe traits genéricos de tamanho de bloco/chave/IV usados por toda a RustCrypto — `crypto-common/src/lib.rs` · `KeyIvInit`
✓ Crate guarda-chuva que apenas reexporta os outros crates por feature, sem lógica própria — `crypto/src/lib.rs` · `common`
✓ Traits de funções hash (update/finalize/XOF) e MAC, novamente só interfaces — `digest/src/lib.rs` · `ExtendableOutput`
✓ Define a trait de curvas elípticas genéricas (tipo de campo, ordem, serialização) — `elliptic-curve/src/lib.rs` · `Curve`
✓ Define KEM (encapsulate/decapsulate) com geração de par de chaves — `kem/src/lib.rs` · `Kem`
✓ Define KDF e KDF baseada em senha como traits de derivação de chave — `kdf/src/lib.rs` · `Kdf`

### hoarchi/vibekanban — indisponível

repositório inexistente ou privado

### ionexenergy/ionex-e-bill — indisponível

repositório inexistente ou privado

### janedev/code-review-assistant — indisponível

repositório inexistente ou privado

### jarvis/openjarvis — indisponível

repositório inexistente ou privado

### jb-engine/cp-theme-backend — indisponível

repositório inexistente ou privado

### karpathy/442a6bf555914893e9891c11519de94f — indisponível

repositório inexistente ou privado

### karpathy/autoresea — indisponível

repositório inexistente ou privado

### khakiskech/khakisketcher — indisponível

repositório inexistente ou privado

### langchain-ai/langgraph-studio — indisponível

repositório inexistente ou privado

### lego-sudo/personal-council — indisponível

repositório inexistente ou privado

### lithos-ai/motus — indisponível

repositório inexistente ou privado

### llama/llama_index — indisponível

repositório inexistente ou privado

### minedojo/voya — indisponível

repositório inexistente ou privado

### mobetta8/eve — indisponível

repositório inexistente ou privado

### nickreese/nickreese.github.io — indisponível

repositório inexistente ou privado

### nickytonline/npm-shai-hulud-scanner — indisponível

repositório inexistente ou privado

### nicobailon/compound-engineering — indisponível

repositório inexistente ou privado

### nntrivi2001/wordsmith — indisponível

repositório inexistente ou privado

### noahshinn024/reflexion — indisponível

repositório inexistente ou privado

### obra/elements-of-style — indisponível

repositório inexistente ou privado

### obra/simple-greeter — indisponível

repositório inexistente ou privado

### omarvii/claude-alloy — indisponível

repositório inexistente ou privado

### org/backend — indisponível

repositório inexistente ou privado

### org/myproject — indisponível

repositório inexistente ou privado

### org028658/thesecondbrain — indisponível

repositório inexistente ou privado

### owner/repo — indisponível

repositório inexistente ou privado

### packages/harness — indisponível

repositório inexistente ou privado

### presidio-analyzer/presidio — indisponível

repositório inexistente ou privado

### privacy-tech-lab/gdpr-validator — indisponível

repositório inexistente ou privado

### project/repo — indisponível

repositório inexistente ou privado

### qwen/qwen3.6-35b-a3b — indisponível

repositório inexistente ou privado

### rdmurugan/sabhaos — indisponível

repositório inexistente ou privado

### rjspence3/claude-code-toolkitfor — indisponível

repositório inexistente ou privado

### robzilla1738/htmlshop — indisponível

repositório inexistente ou privado

### rohan27/youtube — indisponível

repositório inexistente ou privado

### sakeh0017/thesis-polish — indisponível

repositório inexistente ou privado
