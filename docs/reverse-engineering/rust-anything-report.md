# Relatório de engenharia reversa por leitura: erkamyaman/rust-anything

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.
> Paleta conceitual escolhida: terminal âmbar sobre grafite (tema de ferramenta de migração/verificação — nada de roxo/índigo).

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/erkamyaman/rust-anything (`Cargo.toml:11`) |
| Commit | `0b61390f323e2a9cca4aad242a666f06a0a973ad`, de 02/12/2026 (cabeçalho fornecido). Clone raso: `raso=true` |
| Versão | `5.1.0` (`Cargo.toml:3`); MSRV `1.97` (`Cargo.toml:8`) |
| Licença | MIT OR Apache-2.0 dual (`Cargo.toml:6`, `LICENSE-MIT:1`, `LICENSE-APACHE:1`) |
| Coordenadas | crates.io e npm (`README.md:10-17`); publicação por trusted publishing (`.github/workflows/release.yml:112-143`) |
| Linguagens do núcleo | Rust (todo o binário e biblioteca) |
| Linguagens-alvo (migração) | TS/JS, Python, C, Go, Ruby, Java, Kotlin, PHP, C#, PowerShell, Swift (`src/lang/mod.rs:87-100`) |
| Arquivos versionados | 3553 (cabeçalho) |

Medição de tamanho (só o cabeçalho fornecido, sem contar linhas):

| Ext. | Arquivos |
|---|---|
| .md | 937 |
| .toml | 579 |
| .rs | 563 |
| .body | 514 |
| .json | 146 |
| .svg | 107 |
| .ts | 77 |
| .jsonl | 71 |
| .tsx | 67 |
| .mjs | 61 |
| .lock | 60 |
| .cjs | 27 |
| .java | 25 |
| .php | 23 |
| .py | 21 |
| .h / .c | 16 / 15 |
| .rb | 13 |
| .go | 12 |

## 2. Propósito e público

- **O código faz:** migração incremental de codebases para Rust, verificada em cada passo contra o comportamento gravado do original. O loop por unidade é `analyze → bridge → record → port src/port.rs → build → diff → shadow → gate` (`src/main.rs:2649`). Um app inteiro usa `app record`/`front-door`/`wire`/`lift`/`drift` (`src/main.rs:2757-2760`, `src/app.rs:2586-2591`).
- **O README diz:** "Migrate your app to Rust, and check it still behaves the same" (`README.md:21`).
- **Público:** times migrando bibliotecas, CLIs ou servidores de 11 linguagens para Rust, e agentes de codificação (Claude Code, Codex, Cursor, Gemini CLI, OpenCode) acionados via MCP (`README.md:144`, `.mcp.json:1-9`).

## 3. Arquitetura e stack

Binário único em Rust (`src/main.rs:20-30`) com subcomandos `clap`. Biblioteca `rust_anything` expõe 60+ módulos em `src/lib.rs` [NÃO-VERIFICADO: linha não confirmada].

| Camada | Módulo | Peças-chave (âncora) |
|---|---|---|
| CLI | `src/main.rs` | `Cli` em `src/main.rs:32-35`; enum `Cmd` em `src/main.rs:52-631` lista todos os subcomandos |
| Despacho por linguagem | `src/lang/mod.rs` | `Lang` enum (`src/lang/mod.rs:87-100`); `detect` (`src/lang/mod.rs:138-252`); `discover`/`scan`/`resolve`/`exports` (`src/lang/mod.rs:317-430`) |
| Planejamento | `src/analyze.rs`, `src/profile.rs`, `src/whole_app.rs` | [NÃO-VERIFICADO em detalhe] |
| Ponte/bindings | `src/bridge.rs`, `src/codegen*.rs` | Um `Manifest` por crate (`src/bridge.rs`); `codegen_batch`, `codegen_c`, `codegen_py` etc. (`src/lib.rs:21-33`) |
| Gravação | `src/recording.rs`, `src/harness.rs`, `src/from_tests.rs` | `RECORDED_FROM="recorded-from.json"` e `KNOWN_DIFFS="known-diffs.jsonl"` (`src/recording.rs:18-19`); fingerprint FNV-1a (`src/recording.rs:23-60`) |
| Verificação | `src/gate.rs`, `src/fuzz.rs`, `src/selftest.rs`, `src/batch_check.rs` | `Check { name, passed, detail, fix }` (`src/gate.rs:18-25`); `fuzz` em `src/fuzz.rs:500`; plantas em `src/selftest.rs:12-30` |
| App-level | `src/app.rs`, `src/app_shadow.rs`, `src/drift.rs`, `src/front_door.rs`, `src/lift.rs`, `src/wire.rs` | `Config` em `src/app.rs:84-118`; `drift` em `src/drift.rs:54` |
| Efeitos colaterais | `src/effects.rs` | `Sinks` HTTP/SMTP (`src/effects.rs:335-389`); `HttpResponseRule` (`src/effects.rs:27-178`) |
| Regras/auditoria | `src/rules.rs`, `src/audit.rs` | `rust/RULES.md` (`src/rules.rs:15`); `rust/audit.jsonl` (`src/audit.rs:24`) |
| MCP | `src/mcp.rs`, `src/mcp_prompts.rs` | `serve()` stdio (`src/mcp.rs:182`); `handle` (`src/mcp.rs:339`); tools em `TOOL_META` (`src/mcp.rs:588-669`) |
| Agentes/setup | `src/setup.rs`, `src/go.rs` | [NÃO-VERIFICADO em detalhe] |

Stack direta lida (`Cargo.toml:16-46`): clap 4 (derive), serde/serde_json (float_roundtrip, preserve_order, unbounded_depth), regex, sha2, toml_edit, tree-sitter + 11 parsers de linguagem (c, c-sharp, go, java, kotlin-ng, php, powershell, python, ruby, swift), oxc (parser/ast/syntax 0.158 para TS/JS), ignore, percent-encoding, json5, encoding_rs, anyhow.

## 4. Funcionalidades principais (foco F34 34.4)

**Comandos `record` / `diff` / `fuzz` / `gate`**

- `record` em `src/main.rs:124-203`: roda o original com entradas geradas e dadas, grava retorno/erro/impressão em `cases.jsonl`. Flags-chave: `--count` (200 default, `src/main.rs:1268-1269`), `--inputs` JSONL (`src/main.rs:1268-1269`), `--from-tests` + `test_command` após `--` (`src/main.rs:168-172`), `--pin-clock` fixa `Date.now`/`Math.random`/`time.time`/`random` (`src/main.rs:186-188`), `--sandbox` bubblewrap/sandbox-exec (`src/main.rs:196-197`), `--float-tolerance` salvo no crate (`src/main.rs:179-180`), `--ignore-key-order` e `--messages` (`src/main.rs:153-165`), `--allow-dropped N` (`src/main.rs:201-202`), `--profile android` para JNI (`src/main.rs:174-178`).
- `diff` em `src/main.rs:228-263`: replay dos casos gravados contra o módulo Rust; `--redact` omite valores (`src/main.rs:255-256`), `--json` para máquina (`src/main.rs:1890-1891`).
- `fuzz` em `src/main.rs:284-320` e `src/fuzz.rs:500-645`: semente nova por round (`src/fuzz.rs:79`), lock exclusivo da gravação (`src/fuzz.rs:243-336`), se o run morre (SIGINT/SIGTERM/timeout de CI) não há handler de sinal: a cópia em `fuzz-restore/` fica, e o próximo comando que lê a gravação restaura `cases.jsonl` (`src/fuzz.rs:120-125`, `src/fuzz.rs:163-196`), `--keep mismatches|all` (`src/fuzz.rs:79-86`), `--generator` aceita comando externo (`src/fuzz.rs:649-684`).
- `gate` em `src/main.rs:451-481` e `src/gate.rs`: a definição de "pronto" (seção 8). `--held-out-cases`/`--held-out-seed` (`src/main.rs:463-467`), `--accept-known-diffs N` (`src/main.rs:473-474`), `--accept-smaller-recording` (`src/main.rs:476-477`), `--accept-dropped N` (`src/main.rs:479-480`).

**Efeitos colaterais (dublês HTTP/SMTP, banco)**

- `EffectsConfig` em `src/effects.rs:180-203`: `http`, `smtp`, `smtp_parts`, `env`, `http_responses`, `db_reset`, `db_dump`.
- Sink HTTP em `src/effects.rs:778-891`: lê request linha a linha, suporta chunked, grava método/URL/content-type/body, responde com `HttpResponseRule` casadas em ordem (`src/effects.rs:28`), wildcard `*` e `@file` (`src/effects.rs:28-63`).
- Sink SMTP em `src/effects.rs:369-381`: modo `smtp` grava headers+MIME decodificados, `smtp-raw` grava DATA cru; portas em `SMTP_HOST`/`SMTP_PORT`/`RUST_ANYTHING_SMTP_SINK` (`src/effects.rs:413-420`).
- Proxy vars `HTTP_PROXY`/`HTTPS_PROXY`/`ALL_PROXY` apontam para o sink; `NO_PROXY` esvaziado (`src/effects.rs:398-411`); CONNECT HTTPS é gravado e recusado com 502 (`src/effects.rs:397-403`).
- `--db-reset` roda no cwd do case antes do snapshot; `--db-dump` roda depois e seu stdout vai para o `.effects` do case (`src/effects.rs:434-473`). Falha do dump vira `(db dump failed: ...)` no texto, não estado a casar (`src/effects.rs:18-23`).
- `--effect-env VAR=http-url|smtp-host|smtp-port|smtp-url` liga o sink correspondente (`src/effects.rs:248-264`); `--effect-response "POST /v1/charges=201 @fixtures/charge.json"` enfileira respostas canônicas (`src/effects.rs:265-270`).

**`selftest` com portes errados plantados**

- 17 plantas em `src/selftest.rs:133-151`: `NoOp`, `AlwaysThrows`, `WrongErrorType`, `Table`, `MarkedTable`, `Exits`, `ShellsOut`, `ShellsOutMarked`, `ReadsRecording`, `Prints`, `OutsideRecording`, `DeleteRecordedFrom`, `DeleteCases`, `LegacyMark`, `KnownDiffs`, `Tolerance`, `Good`.
- Cada planta tem `Expect` (`src/selftest.rs:202-234`) dizendo qual check deve recusar (`diff`, `gate: literals`, `gate: runtime, spawns`, `gate: held-out`, `gate: accepted diffs`, `gate: recording`).
- Originais built-in em JS e Python (`src/selftest.rs:238-293`) com `shout`/`grade`/`half`.
- `--strict` transforma gaps documentados em falha (`src/selftest.rs:49`); `--only` filtra por id (`src/selftest.rs:51`); `--keep` preserva o scratch (`src/selftest.rs:47`).
- Gaps documentados: `Prints` é known-gap porque `diff` de unidade compara retorno/erro, não stdout real (`src/selftest.rs:222-226`).

**`rules --add`**

- `src/rules.rs:72-137`: append em `rust/RULES.md` (ou `spec/RULES.md` para new app, `src/rules.rs:44-49`); lock de arquivo entre leitura e escrita (`src/rules.rs:98-100`); duplicatas exatas são puladas (`src/rules.rs:108-115`); cada regra vira bullet `- ` (`src/rules.rs:123-125`).
- `section` (`src/rules.rs:140-154`) monta o bloco `## Project rules` incluído em todo prompt que `go` escreve para o agente (teste em `tests/rules.rs:123-152`).
- Caminho de crate é resolvido para o repo de origem via `Manifest.root` (`src/rules.rs:33-40`).

**`drift`**

- `src/drift.rs:54-152`: roda o original e (opcionalmente) o build contra `rust/app-cases`, classifica cada caso como `changed` (original mudou), `failing` (build regrediu) ou ambos, e lista exemplos documentados não gravados (`src/drift.rs:39`).
- Recusa rodar em biblioteca: manda usar `map --check` (`src/drift.rs:63-69`).
- Relatório em `drift-report.md` com diffs em fence triple-backtick protegida por zero-width space (`src/drift.rs:175-181`, teste `src/drift.rs:375-390`).

**`audit.jsonl`**

- `src/audit.rs:24-161`: append-only, uma linha JSON por mudança (`enable`/`disable`/`gate`/`app wire`/`app lift`/`go`), com `time` UTC (`src/audit.rs:29-48`), `version` do crate, `commit` git HEAD (`src/audit.rs:179-191`), `unit`/`crate_dir`/`files`/`functions`/`cases`/`gate`.
- Lock entre check de `\n` final e write (`src/audit.rs:147-160`); linha "torn" recebe `\n` antes da próxima entrada (`src/audit.rs:151-158`).
- `read` ignora linhas inválidas e conta em `unreadable` (`src/audit.rs:120-125`); `summary` (`src/audit.rs:355-408`) é o texto de uma linha para `log`/map.

**Servidor MCP**

- `src/mcp.rs:28-209`: stdio JSON-RPC 2.0, uma thread writer, uma thread por `tools/call`, ping e `notifications/cancelled` respondidos em paralelo.
- Catálogo em `TOOL_META` (`src/mcp.rs:588-669`) com `readOnlyHint`/`destructiveHint`/`idempotentHint`/`openWorldHint` por ferramenta; `enable`/`disable`/`go`/`app_lift` marcados destructivos.
- Cancelamento mata o process group dos filhos (`src/mcp.rs:91-103`, `src/mcp.rs:47-58`); `CANCELLED_GRACE=5s` espera threads canceladas (`src/mcp.rs:37`).
- `skills/list` e `resources/read` servem `SKILL.md` e arquivos com digest SHA-256 (`src/mcp.rs:430-458`).
- `verdict_failed` (`src/mcp.rs:297-322`) deriva `isError`/`verdict` de cada ferramenta (gate passed/failed, diff com `failed>0`, drift `drifted`, etc.).

**GitHub Action**

- `action.yml:1-43`: composite, instala `rust-anything@$VERSION` via npm global (`action.yml:21-25`), itera `for crate in $CRATES` e roda `rust-anything gate "$crate"` (`action.yml:30-42`); falha se `crates` vier vazio para evitar "pass" enganoso (`action.yml:31-34`).

**Como o gate decide "pronto"** (detalhe na seção 8).

**Suporte por linguagem** (detalhe na seção 9).

## 5. Modelo de extensão / integrações / APIs expostas

- **Servidor MCP stdio:** `rust-anything mcp` (`src/main.rs:541`); cliente aponta via `.mcp.json:1-9` ou skill. Ferramentas listadas em `src/mcp.rs:588-669`.
- **Skill MCP:** `skills/list`, `skills/get` e `resources/read` em `src/mcp.rs:387-413`; frontmatter vem do cabeçalho YAML de `SKILL.md` (`src/mcp.rs:438-458`).
- **GitHub Action:** `action.yml` consome o binário publicado no npm (`action.yml:21-25`).
- **Plugins de linguagem:** `src/lang/mod.rs:9-19` agrega `c`, `csharp`, `go`, `java`, `kotlin`, `php`, `powershell`, `python`, `ruby`, `swift`, `syntax`. Cada um entrega `discover`/`scan`/`resolve`/`exports`/`lookup` (`src/lang/mod.rs:317-446`).
- **Composição de apps:** `app front-door` gera `rust/app` (axum para servidor, clap para CLI, crate-reexport para biblioteca — o README diz, `README.md` [NÃO-VERIFICADO: linha não confirmada]); `app wire` conecta unidades a rotas/comandos; `app lift` remove o fallback quando tudo está em Rust [NÃO-VERIFICADO em detalhe].
- **Extensibilidade de efeitos:** `EffectsConfig::merge` (`src/effects.rs:279-312`) permite regravar mantendo flags anteriores; `HttpResponseRule` aceita wildcards e `@file` (`src/effects.rs:48-135`).

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Crates de unidade | `<repo>/rust/<unit>-rs/` | `src/main.rs:83-85` |
| Manifest do crate | `<crate>/rust-anything.json` | `src/bridge.rs` (MANIFEST, citado em `src/rules.rs:34`) |
| Gravação de casos | `<crate>/cases.jsonl` | `src/harness.rs` (CASES, citado em `src/recording.rs:18`) |
| Fingerprint do original | `<crate>/recorded-from.json` | `src/recording.rs:18`, escrita em `src/recording.rs:113-146` |
| Diferenças aceitas | `<crate>/known-diffs.jsonl` | `src/recording.rs:19` |
| Regras de projeto | `<repo>/rust/RULES.md` | `src/rules.rs:15` |
| Log de auditoria | `<repo>/rust/audit.jsonl` | `src/audit.rs:24` |
| Mapa do porte | `<repo>/rust/PORT_MAP.md` | `src/main.rs:572-574` |
| Cases de app inteira | `<repo>/rust/app-cases/` com `rust-anything.json` | `src/app.rs:22-23`, `src/app.rs:84-118` |
| Shadow de app | `<repo>/rust/app-cases/shadow/mismatches.jsonl` | README descreve; [NÃO-VERIFICADO no fonte fornecido] |
| Estado temporário de fuzz | `<crate>/.rust-anything/fuzz-restore/` | `src/fuzz.rs:79-146` |
| Histórico de diff | `<crate>/.rust-anything/diff-history.jsonl` | `src/recording.rs:853` |
| Baseline de testes do gate | `<crate>/.rust-anything/tests.json` | `src/gate.rs:374` |
| Lock de gravação | `<crate>/.rust-anything/recording.lock` | `src/fuzz.rs:249-253` |

Persistência é toda em arquivos JSON/JSONL/Markdown no repo ou no crate; nada de banco, nada de vetor. `audit.jsonl` é append-only por desenho (`src/audit.rs:1-8`).

## 7. Segurança

Avaliação só pelo que li, sem executar.

- **Sandbox de `record`:** `--sandbox` invoca bubblewrap (Linux) ou sandbox-exec (macOS), sem rede, repo read-only, limite de CPU e (Linux) memória (`src/main.rs:192-197`). Em macOS loopback fica aberto para `--http`/sinks; em Linux bubblewrap não combina com sinks (`src/main.rs:787-791`).
- **Rede do MCP:** stdio puro, nenhuma porta aberta (`src/mcp.rs:28-30`).
- **Rede dos sinks de efeitos:** sempre `127.0.0.1:0` (`src/effects.rs:727`); portas expostas só via variáveis de ambiente do processo filho (`src/effects.rs:391-432`). HTTPS via proxy recebe CONNECT e é recusado com 502 (`src/effects.rs:810-816`).
- **Segredos no CI:** `sh scripts/check-secrets.sh --all` antes de qualquer build (`.github/workflows/ci.yml:60`). Conteúdo do script [NÃO-VERIFICADO].
- **Telemetria:** não vi chamada de analytics/posthog/sentry no código lido. O manifesto não lista crate de telemetria (`Cargo.toml:16-46`).
- **Binários versionados:** release workflow constrói 5 alvos (linux-x64, linux-arm64, darwin-arm64, darwin-x64, win32-x64), assina SHA256SUMS e publica via trusted publishing no npm e crates.io (`.github/workflows/release.yml:22-143`).
- **Unsafe:** `gate` tem check `unsafe` que exige `// SAFETY:` (`src/gate.rs:96`); o próprio crate proíbe `unsafe` com `unsafe_code = "forbid"` em `[lints.rust]` (`Cargo.toml:48-49`) — nível `forbid` é erro de compilação, equivalente ao `#![forbid(unsafe_code)]` no crate, não aviso. [NÃO-VERIFICADO se crates gerados herdam forbid.]
- **CodeRabbit/dependabot:** `.coderabbit.yaml:1`, `.github/dependabot.yml:1` presentes; regras [NÃO-VERIFICADO].
- **threat-db/OSV não foram consultados nesta rodada.**

## 8. Como o gate decide "pronto"

`gate` (`src/main.rs:451-481`, `src/gate.rs`) é a definição de done de uma unidade. Cada check vira um `Check { name, passed, detail, fix }` (`src/gate.rs:18-25`) com guia de correção em `fix_for` (`src/gate.rs:83-154`).

- **Fmt/clippy/test:** `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (`src/gate.rs:91-95`).
- **Unsafe:** todo `unsafe` precisa de `// SAFETY:` acima; sem isso o check falha (`src/gate.rs:96`).
- **Ported:** nenhuma função stub em `src/port.rs` (`src/gate.rs:97-100`).
- **Size:** porta não pode passar de `MAX_GROWTH = 3.0x` + `ALLOWANCE = 50` linhas do original (`src/gate.rs:170-171`, check em `src/gate.rs:324-359`).
- **Literals:** scanner de Rust (`scan_rust` em `src/gate.rs:408-434`, `scan_all` em `src/gate.rs:508-729`) extrai strings e números; se ≥ `LITERALS_FAIL=3` valores gravados aparecem literais no código, falha — a menos que a linha tenha `// recorded-literal: <razão>` (`src/gate.rs:409-422`, `src/gate.rs:409-415`).
- **Runtime:** detecta porta que só chama o original ou lê a gravação (`src/gate.rs:106-110`); `// SPAWNS:` marcado também é pego pelo selftest (`src/selftest.rs:493-500`).
- **Accepted diffs:** entradas novas em `known-diffs.jsonl` desde o último gate passing reprovam, a menos que `--accept-known-diffs N` as confirme (`src/main.rs:471-474`, guidance em `src/gate.rs:111-115`).
- **Tests:** queda no número de testes do crate em relação ao baseline `.rust-anything/tests.json` falha (`src/gate.rs:116-119`).
- **Build/API:** compila e exporta todas as funções/classes do `Manifest` (`src/gate.rs:243`, `src/gate.rs:243-245`).
- **Recording:** `verify` em `src/recording.rs:504-690` checa fingerprint do original, hash das primeiras N linhas de `cases.jsonl`, `loosened` (tolerância/key_order/messages) consistente, casos dropped não aceitos sem `--accept-dropped`.
- **Behavior:** `diff` dos casos gravados; qualquer mismatch que não esteja em `known-diffs` falha (`src/gate.rs:125-128`).
- **Batch:** para funções em lote, `Index` em `src/port.rs` precisa casar com o esperado (`src/gate.rs:49-80`, `src/gate.rs:129-141`).
- **Held-out:** após behavior passar, roda `held_out_cases` (default `HELD_OUT_CASES`) de entradas frescas + perturbadas a partir de `held_out_seed` (`src/main.rs:461-467`); só TS/JS napi e Python PyO3 têm o caminho testado end-to-end (`src/fuzz.rs:686-698`).
- **Stall:** `recording::track` (`src/recording.rs:868-899`) marca `stalled` quando as últimas 3 mudanças de `port.rs` não ganharam nenhum caso novo.

Passa quando todos os checks acima passam; o veredito vai para `audit.jsonl` via `audit::gate` (`src/audit.rs:273-302`).

## 9. Suporte por linguagem

- Enum `Lang` com 11 variantes em `src/lang/mod.rs:87-100`: `Ts`, `Python`, `C`, `Go`, `Ruby`, `Java`, `Kotlin`, `Php`, `Csharp`, `Powershell`, `Swift`.
- Detecção automática por manifestos (`go.mod`, `pom.xml`, `build.gradle(.kts)`, `.csproj`/`.sln`/`.slnx`, `pyproject.toml`, `Gemfile`, `composer.json`, `package.json`, `Package.swift`) e, na falta, por contagem de extensões (`src/lang/mod.rs:138-252`).
- Kotlin DSL com só fontes `.kt` vira Kotlin; módulo misto `.kt`+`.java` fica Java (`src/lang/mod.rs:149-200`, testes `src/lang/mod.rs:467-512`).
- **TS/JS:** ponte `napi` ou `wasm` (`src/main.rs:79-82`); parser oxc (`Cargo.toml:22-27`).
- **Python:** PyO3; `pinned::random`/`randbelow`/`getrandbits` quando `--pin-clock` (`src/main.rs:180-186`).
- **C/Go/Ruby/Java/Kotlin/PHP/C#/PowerShell/Swift:** bridges próprios via `src/codegen_*.rs` e `src/harness_*.rs` (`src/lib.rs:22-57`). Shadow module não existe para PHP/C#/PowerShell/Swift (`src/main.rs:445-447`).
- **Held-out/fuzz** testado end-to-end só para TS/JS napi e Python PyO3; outras linguagens pulam o held-out e dizem por quê (`src/fuzz.rs:686-706`).
- **Android:** `--profile android` em `record`/`build`/`diff` produz/usa JNI em `jniLibs/` (`src/main.rs:173-178`, `src/main.rs:204-226`).

## 10. O que foi lido e o que ficou de fora

**Lidos (com numeração do fornecedor):**
`README.md` (191), `Cargo.toml` (53), `LICENSE-MIT` (22), `LICENSE-APACHE` (177), `action.yml` (43), `.mcp.json` (9), `.github/workflows/ci.yml` (193), `.github/workflows/release.yml` (144), `src/main.rs` (1-900 de 3056), `src/lib.rs` (92), `src/gate.rs` (1-900 de 4543), `src/recording.rs` (1-900 de 1601), `src/fuzz.rs` (1-900 de 1924), `src/effects.rs` (1-900 de 1860), `src/selftest.rs` (1-900 de 1394), `src/rules.rs` (230), `src/drift.rs` (392), `src/audit.rs` (656), `src/mcp.rs` (1-900 de 3121), `src/app.rs` (1-900 de 5612), `src/lang/mod.rs` (514), `tests/selftest.rs` (202), `tests/effects.rs` (846), `tests/rules.rs` (231).

**Não lidos (ficaram de fora):**
`src/analyze.rs`, `src/profile.rs`, `src/go.rs`, `src/bridge.rs`, `src/harness.rs`, `src/front_door.rs`, `src/front_door_http.rs`, `src/lift.rs`, `src/wire.rs`, `src/shadow.rs`, `src/app_shadow.rs`, `src/enable.rs`, `src/package.rs`, `src/doctor.rs`, `src/setup.rs`, `src/spec.rs`, `src/whole_app.rs`, `src/mcp_prompts.rs`, `src/http.rs`, `src/batch_check.rs`, `src/cache.rs`, `src/card.rs`, `src/crates.rs`, `src/error_paths.rs`, `src/from_tests.rs`, `src/library.rs`, `src/mime.rs`, `src/mismatch.rs`, `src/nested.rs`, `src/path_params.rs`, `src/pin.rs`, `src/port_map.rs`, `src/process.rs`, `src/report.rs`, `src/risks.rs`, `src/state.rs`, `src/tolerance.rs`, `src/walk.rs`, todo `src/ts/*`, todo `src/lang/*.rs` (c, csharp, go, java, kotlin, php, powershell, python, ruby, swift, syntax, effects), todos `src/codegen_*.rs` e `src/harness_*.rs`, `scripts/*`, `demo/**` (1747 arquivos), `website/**`, `tests/fixtures/**`, `docs/**`, `.github/ISSUE_TEMPLATE/*`, `CLAUDE.md`, `DECISIONS.md`, `SECURITY.md`, `CHANGELOG.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `.coderabbit.yaml`, `.githooks/pre-commit`, `.github/actionlint.yaml`, `.github/dependabot.yml`, `.github/pull_request_template.md`, `.github/FUNDING.yml`.

## 11. Para o zylos-next (F34)

Licença MIT OR Apache-2.0 (`Cargo.toml:6`, `LICENSE-MIT`, `LICENSE-APACHE`): **código pode ser copiado para o zylos-next com atribuição** (manter `© Erkam Yaman` e o NOTICE do Apache-2.0 se aplicar a cláusula 4d). O README ainda diz "Ports and generated code in your repository are yours" (`README.md:188`), então artefatos que a ferramenta gera não carregam obrigação.

O que vale portar, ligado aos itens F34 do foco:

- **`record`/`diff`/`fuzz`/`gate` como esqueleto de verificação de agente.** O padrão "grave o comportamento observado, replay contra o novo, fuzz com semente para sair da gravação" é diretamente aplicável a skills do zylos que substituem ferramentas externas. Copiável: o formato JSONL de `cases.jsonl`, o fingerprint FNV-1a de `recorded-from.json` (`src/recording.rs:23-60`), a verificação de `loosened` em `verify` (`src/recording.rs:607-628`), e o lock de gravação com cópia de restauração que o próximo comando aplica se o run foi morto — sem handler de sinal (`src/fuzz.rs:120-125`, `src/fuzz.rs:163-196`). Em Rust puro, dá para colar.
- **Efeitos colaterais via sinks 127.0.0.1.** Para o runtime multiagente do zylos, ter um `Sinks` (`src/effects.rs:335-389`) que intercepta HTTP de saída e SMTP em loopback, com `HttpResponseRule` canônicas e `--effect-env VAR=http-url`, resolve o problema de agents que disparam webhooks/mail durante execução sem sujar o mundo real. Código Rust direto em `src/effects.rs:719-762` (`listen`) e `src/effects.rs:778-891` (`serve_http`) é pequeno e autocontido.
- **`selftest` com portes errados plantados.** O padrão de `Plant`/`Expect` (`src/selftest.rs:112-234`) é a melhor maneira que vi de testar o **verificador** do zylos, não só o verificado. Adotar para a camada de avaliação de skills: plantar 10-15 "agentes errados" (no-op, always-throws, wrong-error-type, shells-out, reads-recording, delete-cases, raise-tolerance...) e exigir que o avaliador do zylos pegue cada um pelo check certo.
- **`rules --add` como memória de projeto.** O zylos já tem memórias personalizadas; falta um análogo por-projeto que sobreviva entre sessões e entre agentes. `src/rules.rs:72-137` é ~70 linhas: lock, append deduplicado, bullet `- `. Portar para `~/.zylos/projects/<id>/RULES.md` e injetar no system prompt de toda skill.
- **`audit.jsonl` append-only.** Para o zylos-next, log de decisões de agente (habilitar skill, trocar tool, rodar gate) com UTC+commit+versão em JSONL (`src/audit.rs:136-161`) é ouro para debug e rollback. O truque de inserir `\n` antes quando a última linha estava "torn" (`src/audit.rs:151-158`) vale copiar.
- **`drift` para skills que dependem de ferramentas externas.** Rodar o original (a tool upstream) contra a gravação e listar o que mudou (`src/drift.rs:54-152`) é o que falta no zylos para detectar quando uma CLI/API mudou por baixo de uma skill.
- **MCP stdio com cancelamento por process group.** `src/mcp.rs:91-114` (`track`/`Tracked`) é o padrão certo: cada `tools/call` roda numa thread, guarda os PIDs que criou, e `notifications/cancelled` mata o grupo inteiro. O zylos-next, sendo runtime multiagente, precisa disso para não deixar processos órfãos quando o usuário cancela.
- **GitHub Action composite simples.** `action.yml:18-42` mostra o molde: `npm install -g rust-anything@$VERSION`, loop sobre crates, falha clara se input vazio. Adaptável para skill-registry do zylos.
- **Gate como definição de "pronto".** Os checks `size` (3x+50, `src/gate.rs:170-171`), `literals` com escape `// recorded-literal: razão`, limitado a no máximo 2 isenções (`src/gate.rs:928-930`) e `runtime` (pega porta que chama o original) são ideias prontas para um `zylos gate` que valida skills antes de publicar.

O que **não** portar direto: os módulos `src/lang/*` e `src/codegen_*` são específicos das 11 linguagens-alvo e arrastam tree-sitter/oxc/napi/pyo3. Para o zylos, ficar só com o núcleo (gravação, verificação, efeitos, auditoria, regras, MCP).

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 207 |
| Corretas de primeira | 179 |
| Realocadas para a linha real do símbolo | 25 |
| Caminho corrigido | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 3 |
| Problemas restantes após o conserto | 0 |
| Afirmações conferidas pelo espectro | 19 |
| Corrigidas pelo espectro | 7 |

Correções do espectro:
- §3 `Check {…}`: âncora `src/gate.rs:1933-1940` (é `fn run`) → `src/gate.rs:18-25` (`pub struct Check`).
- §8 `Check {…}`: âncora `src/gate.rs:83-90` (é `fn fix_for`) → `src/gate.rs:18-25`.
- §7 unsafe: "não traz forbid global, só `unsafe_code = "forbid"` como aviso" → `forbid` é erro de compilação, equivale ao forbid no crate (`Cargo.toml:48-49`).
- §4 fuzz: "restaura se SIGINT/SIGTERM cair" → sem handler de sinal; a cópia fica e o próximo comando que lê a gravação restaura (`src/fuzz.rs:120-125`, `src/fuzz.rs:163-196`).
- §11 record/fuzz: "lock com restore em SIGINT" → restauração adiada pelo próximo comando, sem handler (mesmas âncoras).
- §11 gate: `size` `src/gate.rs:3666-3667` (é um teste) → `src/gate.rs:170-171` (`MAX_GROWTH`/`ALLOWANCE`); `literals` `src/gate.rs:106-112` (é texto do check `runtime`) → `src/gate.rs:928-930`, com o teto de 2 isenções.
- §8 held-out: `src/fuzz.rs` [NÃO-VERIFICADO] → `src/fuzz.rs:686-698` (`unsupported`: só Ts+Napi e Python+Pyo3).
