# dioxus: relatório factual de engenharia reversa (lente de repositório)

> Alvo: `github.com/dioxuslabs/dioxus` (pedido como `dioxuslabs/dioxus`; `git remote -v` = `https://github.com/dioxuslabs/dioxus.git`; o `Cargo.toml` raiz declara `repository = "https://github.com/DioxusLabs/dioxus/"`, mesma organização, só muda a caixa; sem redirecionamento nem troca de nome) @ `d1d883956cb9d762e1f14d1429b03e3ccb4234ac` (commit de 2026-11-27 17:51:35 +0000, "dx: vendor OpenSSL in musl builds (#6164)").
> Clone lido: `C:/Users/<usuario>/espectro-repos/dioxus` (git raso, somente leitura; nenhum código, build, teste ou script do alvo foi executado).
> Os caminhos abaixo são relativos à raiz do clone. "(só doc)" quer dizer que a afirmação vem de README/AGENTS/notes/docstring e não foi conferida no código que a implementa. `[NÃO-VERIFICADO]` quer dizer que não foi conferida.
> Escopo: só descrição. Não há comparação com nenhum outro sistema.

## 1. Identificação

| item | valor | fonte |
|---|---|---|
| Nome | Dioxus, framework de UI multiplataforma para Rust | `README.md`, `AGENTS.md` |
| Versão | workspace `0.8.0-alpha.4`; o pacote virtual raiz `dioxus-examples` ainda declara `version = "0.7.5"` e `rust-version = "1.85.0"` (não publicado, `publish = false`) | `Cargo.toml` (`[workspace.package]` e `[package]`) |
| Licença | dupla MIT OR Apache-2.0 | `LICENSE-MIT`, `LICENSE-APACHE`, `Cargo.toml` (`license = "MIT OR Apache-2.0"`) |
| Autoria | `authors = ["Jonathan Kelley"]` no pacote raiz; "small team of fulltime engineers" financiado por patrocinadores (só doc) | `Cargo.toml`, `README.md` ("Full-time core team") |
| Linguagens | Rust (núcleo); JavaScript/TypeScript no interpretador de DOM, na extensão VS Code e nos testes Playwright; Kotlin/Swift só no exemplo de plugin nativo | `git ls-files` (medido), `packages/extension/src/main.ts`, `examples/01-app-demos/geolocation-native-plugin/src/` |
| Tamanho | 1548 arquivos versionados: 895 `.rs`, 136 `.toml`, 100 `.rsx`, 97 `.md`, 55 `.js`, 45 `.css`. Por diretório: packages 1221, examples 246, notes 44, .github 15 | `git ls-files` (medido) |
| LOC Rust | ≈203,2 mil linhas `.rs` no total. Maiores crates: `dx` ≈43,3 mil; `vdom` ≈22,8 mil; `fuzz` ≈12,5 mil; `html` ≈11,4 mil; `desktop` ≈7,9 mil; `fullstack` ≈6,7 mil; `rsx` ≈6,1 mil; `signals` ≈5,1 mil; `web` ≈4,9 mil; `manganis` ≈4,7 mil; `stores` ≈4,7 mil | `git ls-files packages/<x> \| grep .rs \| xargs cat \| wc -l` (medido) |
| Histórico | clone raso (1 commit); cadência não medível pelo git | `git log -1` |

## 2. Propósito e público

- "Build for web, desktop, and mobile, and more with a single codebase. Zero-config setup, integrated hot-reloading, and signals-based state management", com Server Functions e CLI de bundling (só doc: `README.md`).
- Gerência de estado que "combines the best of React, Solid, and Svelte" (só doc: `README.md`, linha 88); modelo de componentes semelhante ao React (`AGENTS.md`).
- Público: desenvolvedores Rust que constroem apps web (WASM), desktop (webview), mobile (iOS/Android), nativo (renderização GPU) e LiveView (`AGENTS.md`, "Platforms").
- Metas de tamanho: "hello world" de ~50kb na web e apps desktop/mobile abaixo de 5mb (só doc: `README.md`).
- O repositório tem guia explícito para agentes de código: `AGENTS.md` aponta para `notes/architecture/00-OVERVIEW.md` a `12-MANIFEST-SYSTEM.md` (13 arquivos; o `AGENTS.md` só lista até `10-WASM-SPLIT.md`), e `.devin/skills/release-alpha/SKILL.md` descreve o corte de release alpha.

## 3. Arquitetura e stack

### 3.1 Workspace (`Cargo.toml`, `members`)

| crate / diretório | papel (conferido) |
|---|---|
| `packages/dioxus` (`dioxus`) | crate de reexportação que o usuário importa (`packages/dioxus/Cargo.toml`) |
| `packages/core` (`dioxus-core`) | a partir da 0.8 é só uma fachada (81 linhas, medido) que reexporta `dioxus-vdom`, signals, hooks, stores, html, document; o nome `dioxus-core` até a 0.7 era o VirtualDOM, que agora é publicado como `dioxus-vdom` (`packages/core/src/lib.rs`, docstring) |
| `packages/vdom` (`dioxus-vdom`) | VirtualDOM: arena, diff, scheduler, scopes, suspense, tasks, runtime, `mutations.rs` com a trait `WriteMutations` (`packages/vdom/src/`) |
| `packages/vdom-template`, `vdom-macro` | representação estática de templates com builder `const`; macros `#[component]`/`rsx!` do núcleo (`packages/vdom-template/Cargo.toml`, `src/`) |
| `packages/oracle` (`dioxus-renderer-oracle`) | renderizador em memória que implementa `WriteMutations` sobre um DOM simulado, para testes e fuzzing (`packages/oracle/src/lib.rs`) |
| `packages/rsx`, `rsx-hotreload`, `rsx-rosetta`, `autofmt` | parsing/geração do `rsx!`, diff de templates para hot-reload, conversão HTML→RSX, formatador (`Cargo.toml`, `AGENTS.md`) |
| `packages/signals`, `stores`, `generational-box`, `hooks` | estado reativo (`signal.rs`, `memo.rs`, `global/`), stores derivados, caixa geracional, hooks (`use_signal`, `use_effect`, `use_memo`, `use_context`, `use_resource`, `use_future`, `use_coroutine`, `use_loader`, `use_action`; medido por grep de `pub fn use_*`) |
| `packages/web` | renderizador WASM (`Cargo.toml`) |
| `packages/desktop` | renderizador webview com `wry` 0.57 (feature `os-webview`) e `tao` 0.37 (`packages/desktop/Cargo.toml`, `Cargo.toml`) |
| `packages/native`, `native-dom` | renderizador nativo sobre Blitz (`blitz-*` `=0.3.0-beta.6`) com backends via `anyrender`: `vello-gpu` (padrão), `vello`, `vello-cpu`, `skia` e variantes `pixels`/`softbuffer` (`packages/native/Cargo.toml`, `[features]`) |
| `packages/liveview` | renderização no servidor com DOM no cliente via WebSocket; `LiveViewSocket` com adaptador para axum (`packages/liveview/src/lib.rs`, `src/pool.rs`) |
| `packages/interpreter` (`dioxus-interpreter-js`) | interpretador JS que aplica mutações no DOM; usa sledgehammer (`packages/interpreter/Cargo.toml`, `src/lib.rs`) |
| `packages/fullstack`, `fullstack-core`, `fullstack-macro`, `fullstack-server` | SSR, hidratação, server functions sobre axum 0.8 (`Cargo.toml`, `packages/fullstack-macro/src/lib.rs`, `packages/fullstack-server/src/config.rs`) |
| `packages/router`, `router-macro`, `history` | roteamento tipado com `#[derive(Routable)]` (`AGENTS.md`; `packages/router-macro/`) |
| `packages/manganis/*`, `asset-resolver`, `const-serialize*`, `const-array-vec` | macro `asset!()` com link sections, macro `#[manganis::ffi]`, resolução de assets, serialização em contexto `const` (`packages/manganis/manganis-macro/src/{asset,linker,ffi}.rs`, `packages/const-serialize/Cargo.toml`) |
| `packages/subsecond/*` | motor de hot-patching em runtime (`packages/subsecond/subsecond/Cargo.toml`, `src/lib.rs`) |
| `packages/devtools`, `devtools-types` | protocolo dev server ↔ app: mensagens `HotReload`, `HotPatchStart`, `FullReloadStart`, `FullReloadFailed`, `FullReloadCommand`, `Shutdown` (`packages/devtools-types/src/lib.rs`, `DevserverMsg`) |
| `packages/wasm-split/*` | divisão de binários WASM em chunks (`packages/wasm-split/wasm-split/Cargo.toml`) |
| `packages/dx`, `cli-config`, `dx-env`, `dx-wire-format`, `cli-telemetry`, `depinfo`, `component-manifest` | CLI `dx` e tipos auxiliares (`packages/dx/src/`) |
| `packages/extension` (`dioxus-ext`) | extensão VS Code (Rust compilado + `src/main.ts`) |
| `packages/logger` | inicialização de `tracing` para web/desktop/fullstack (`packages/logger/src/lib.rs`) |
| `packages/fuzz` (`dioxus-vdom-fuzz`), `packages/playwright-tests/*`, `packages/cli-harnesses/*` | fuzzing, E2E, harnesses de CLI (§8) |

- Atenção: a árvore de `AGENTS.md` ("Workspace Structure") descreve `core/` como "VirtualDOM, components, diffing", o que está desatualizado neste commit (a implementação está em `packages/vdom`); a própria nota 1 de `AGENTS.md` já aponta `packages/vdom`.
- Stack Rust relevante: axum 0.8.9, axum-server, wry, tao, blitz, anyrender/vello/wgpu 30, `generational-box`, tracing (`Cargo.toml`, `[workspace.dependencies]`).

### 3.2 Interfaces
- **CLI `dx`** (`packages/dx/src/cli/mod.rs`, enum de comandos): `new`, `serve`, `bundle`, `build`, `run`, `init`, `doctor`, `shell-completions`, `print`, `translate`, `autoformat`, `check`, `config`, `self-update`, `tools`, `components`, `build-assets`, `hotpatch-tip`.
- **Extensão VS Code**: comandos `extension.htmlToDioxusRsx`, `extension.htmlToDioxusComponent`, `extension.formatRsx`, `extension.formatRsxDocument`, e formatar RSX ao salvar (`packages/extension/package.json`).
- **Instaladores**: `.github/install.sh` e `.github/install.ps1`; `flake.nix` (build `nix build .#dioxus-cli` no CI); `.devcontainer/`.

## 4. Funcionalidades principais

- **Componentes + `rsx!` + VirtualDOM**: diff gera mutações aplicadas por cada renderizador via `WriteMutations` (`packages/vdom/src/mutations.rs`, `packages/vdom/src/diff/`).
- **Estado reativo por signals** `Copy` apoiados em `generational-box` (`packages/signals/Cargo.toml`, `packages/generational-box/`); stores (`packages/stores/src/store.rs`). Exemplos em `examples/04-managing-state/` (signals, memo, context, global, reducer).
- **Hot-reload em duas camadas**: diff de templates RSX (`packages/rsx-hotreload`) e hot-patch de código Rust por Subsecond (`packages/subsecond/subsecond/src/lib.rs`); `dx serve --hotpatch` é declarado experimental (só doc: `README.md`).
- **Fullstack**: server functions com `#[server]`, `#[get]`, `#[post]`, `#[put]`, `#[delete]`, `#[patch]` (`packages/fullstack-macro/src/lib.rs`, linhas 90-170); extratores só do servidor na assinatura do atributo, p.ex. `#[post("/api/authenticate", auth: AuthCookie)]` (`examples/07-fullstack/server_functions.rs`). Exemplos de SSE, WebSocket, upload em streaming, middleware, multipart, auth (`examples/07-fullstack/`).
- **SSR com streaming fora de ordem**: existe `StreamingMode::OutOfOrder`, mas o padrão é `Disabled`; liga-se com `ServeConfig::builder().enable_out_of_order_streaming()` (`packages/fullstack-server/src/config.rs`; uso em `examples/01-app-demos/hackernews/src/main.rs`, linha 15, junto com `use_loader`).
- **Assets**: `asset!()` gera um símbolo em link section com hash do asset que o `dx` processa depois (`packages/manganis/manganis-macro/src/asset.rs`, `linker.rs`); otimização `.avif`, compressão `.wasm` e minificação (só doc: `README.md`).
- **WASM code splitting** (`packages/wasm-split/`), testado por `packages/playwright-tests/wasm-split.spec.js`.
- **Bundling** web, desktop e mobile (`.apk`/`.ipa` só doc: `README.md`); código Apple/Android em `packages/dx/src/build/apple.rs` e manifesto unificado (§5).
- **`dx components`**: adiciona componentes de um registro git, por padrão `https://github.com/dioxuslabs/components` (`packages/dx/src/cli/component.rs`, linha 432). Os "primitive components modeled after shadcn/ui and Radix-Primitives" não estão neste repositório (só doc: `README.md`).

## 5. Modelo de extensão, integrações e APIs expostas

- **Renderizadores customizados**: implementar `WriteMutations` (`packages/vdom/src/mutations.rs`); exemplo dentro do repo é `RendererOracle` (`packages/oracle/src/lib.rs`).
- **Plugins nativos por FFI**: macro `#[manganis::ffi]` (`packages/manganis/manganis-macro/src/lib.rs`, linha 292, `ffi.rs`); exemplo completo com Kotlin (`src/android/.../GeolocationPlugin.kt`) e Swift (`src/ios/plugin/Sources/GeolocationPlugin.swift`) em `examples/01-app-demos/geolocation-native-plugin/` (o código do plugin traz cabeçalho de copyright "Tauri Programme within The Commons Conservancy").
- **Manifesto unificado `Dioxus.toml`**: `[permissions]` (p.ex. `location`), `[ios]`, `[ios.plist]`, `[[ios.widget_extensions]]`, `[android]`; o `dx` mapeia para identificadores de plataforma (`ACCESS_FINE_LOCATION`, `NSLocationWhenInUseUsageDescription`) em `packages/dx/src/config/manifest.rs` e `manifest_mapper.rs`; schema em `packages/dx/schema.json`. Exemplo: `examples/01-app-demos/geolocation-native-plugin/Dioxus.toml`.
- **Integrações**: axum (backend customizado em `examples/07-fullstack/custom_axum_serve.rs`), TailwindCSS (`packages/dx/src/tailwind.rs`, `examples/10-integrations/tailwind`), PWA, textura WGPU e native headless (`examples/10-integrations/`).
- **LiveView**: qualquer WebSocket convertível em `LiveViewSocket` (`packages/liveview/src/pool.rs`).
- **A2A / MCP / agentes**: não há integração em código; a superfície para agentes é documental (`AGENTS.md`, `notes/architecture/`, `.devin/skills/`).

## 6. Estado, persistência e memória

- **Estado em memória**: signals e stores com validade por geração (`packages/generational-box/`, `packages/signals/src/`); contexto por `use_context` (`packages/hooks`/`packages/vdom`, medido por grep).
- **Serialização `const`**: `const-serialize` ("A serialization framework that works in const contexts"), usada pelo sistema de assets (`packages/const-serialize/Cargo.toml`, `AGENTS.md`).
- **Persistência**: nenhum crate de `packages/` usa SQLite/sqlx/rusqlite nem expõe hook de `localStorage` (grep por `sqlite|sqlx|rusqlite|localstorage|use_persistent`, medido). Persistência aparece só em exemplos: `examples/01-app-demos/hotdog/src/backend.rs`, `examples/07-fullstack/auth/src/auth.rs`, `examples/07-fullstack/server_state.rs`.
- **Estado da CLI**: arquivo TOML global de configurações (`packages/dx/src/settings.rs`, "settings toml file"); telemetria gravada em disco e enviada na execução seguinte (§7).

## 7. Segurança, isolamento e permissões

- **XSS**: interpolação de texto no `rsx!` é escapada; o exemplo `examples/09-reference/xss_safety.rs` mostra um `<script>` renderizado como texto. Há escape deliberado `dangerous_inner_html` (`packages/html/src/attribute_groups.rs`, linhas 275-279).
- **Permissões mobile** declaradas em `Dioxus.toml` e mapeadas pela CLI (§5).
- **Webview desktop**: com `disable_context_menu` injeta script que bloqueia o menu de contexto; senão chama `with_devtools(true)` (`packages/desktop/src/webview.rs`, ~linhas 564-570). Política CSP ou sandbox de webview: nada encontrado por grep de `content-security-policy` em `packages/desktop/src` (medido) [NÃO-VERIFICADO] em profundidade.
- **Telemetria da CLI (opt-out, ligada por padrão)**: eventos anonimizados enviados ao PostHog por proxy `https://dx-cli-stats.dioxus.dev/` (`packages/dx/src/logging.rs`, `posthog_endpoint`). Desliga com a feature de compilação `disable-telemetry`, `DX_TELEMETRY_ENABLED=false|0`, `TELEMETRY=false|0` ou `dx config set disable-telemetry true` (`packages/dx/src/settings.rs`, `telemetry_disabled`).
- **`unsafe`**: 53 arquivos `.rs` em `packages/` contêm `unsafe ` (medido); só `subsecond/src/lib.rs` tem 29 ocorrências (medido). Não auditado.
- **Política de vulnerabilidades**: reporte privado por e-mail, GitHub Security Advisories e RustSec (só doc: `notes/SECURITY.md`).
- **Supply-chain**: dependabot só para `github-actions` (`.github/dependabot.yml`); nenhum `cargo-deny`/`cargo-audit` em `.github/` (grep, medido). CI roda `-Zdirect-minimal-versions` (job `min-deps` em `.github/workflows/main.yml`). Pins exatos por causa de `rust-version`: `kstring = "=2.0.2"`, `cargo-util-schemas = "=0.14.1"`, `home = "=0.5.11"` (`packages/dx/Cargo.toml`); `prettier-please` é declarado "a fork of pretty please for tests" (`Cargo.toml`, linha 221).

## 8. Observabilidade, testes, CI e maturidade

- **Observabilidade**: `dioxus-logger` sobre `tracing` (`packages/logger/src/lib.rs`); a CLI separa logs internos (arquivo) e de usuário (TUI) por campos `dx_src`/`dx_no_fmt`, gera flamegraph por build e emite eventos de telemetria (`packages/dx/src/logging.rs`, `packages/dx/src/build/builder.rs`); feature `tokio-console` (`packages/dx/Cargo.toml`).
- **Testes**: 847 anotações `#[test]`/`#[tokio::test]` em `packages/` (medido por grep); 23 specs Playwright (liveview, web, rotas, fullstack, hidratação, suspense, wasm-split, hot-patch web) em `packages/playwright-tests/` (medido); testes headless do desktop (`check_events`, `check_rendering`, `check_forms` em `packages/desktop/Cargo.toml`, `headless_tests/`); fuzzer estruturado com libFuzzer + Mutatis que compara renderização incremental contra snapshots de rebuild (`packages/fuzz/README.md`, `packages/fuzz/src/`); harnesses de CLI em `packages/cli-harnesses/` (medido: 19 diretórios). Nenhum teste foi executado nesta análise.
- **CI**: 2 workflows (`.github/workflows/main.yml` "CI" e `publish.yml` "Publish CLI") mais `setup-dev-drive.ps1`. Jobs de `main.yml`: rust (gate de caminhos e toolchains), typos, link-check (lychee), lint (`cargo fmt --check`, `cargo clippy ... -D warnings`), docs, test-docs, smoke de bundle Linux/macOS/Windows, windows, playwright, test, release-test, matrix_test, min-deps, nix. Ações próprias: `free-disk-space`, `rust-cache` e `prune-cargo-target` (marca fingerprints na restauração e apaga unidades não lidas antes de salvar o cache; `.github/actions/prune-cargo-target/action.yml`). `codecov.yml` presente.
- **Maturidade**: série 0.8 em alpha (`0.8.0-alpha.4`); renderizador nativo e `--hotpatch` rotulados experimentais (só doc: `README.md`). Traduções do README em 6 línguas (`notes/translations/`).

## 9. Limitações e lacunas observadas

- Renderizador nativo (Blitz `0.3.0-beta.6`) e hot-patch de Rust são experimentais (só doc: `README.md`; versões beta em `Cargo.toml`).
- Exemplos do branch principal exigem dioxus e CLI do git; exemplos para a versão estável estão no branch `0.6` (só doc: `README.md`, linha 240).
- Documentação interna parcialmente desatualizada: `AGENTS.md` descreve `core/` como VirtualDOM e lista notas só até `10-WASM-SPLIT.md`; descrições de crates copiadas erradas (`dioxus-stores` = "Server function macros for Dioxus"; `dioxus-component-manifest` = "Wire format for the dioxus CLI telemetry type"; `dioxus-rsx-rosetta` = "Autofomatter") (`packages/stores/Cargo.toml`, `packages/component-manifest/Cargo.toml`, `packages/rsx-rosetta/Cargo.toml`).
- Pacote raiz com versão `0.7.5`/`rust-version 1.85.0` divergente do workspace `0.8.0-alpha.4` (`Cargo.toml`).
- Sem persistência de dados no framework (§6).
- Telemetria da CLI ligada por padrão (§7).
- `packages/devtools/src/lib.rs` `apply_changes` faz `try_apply_changes(dom, msg).unwrap()` (pânico em falha de hot-reload).
- Acessibilidade: o renderizador nativo traz feature `accessibility` ligada por padrão (`packages/native/Cargo.toml`); no webview/web depende do HTML do usuário. Desempenho em hardware fraco: [NÃO-VERIFICADO].

## 10. Lentes executadas e skips

- **Lente executada**: só a de repositório (leitura estática do clone com Read/Grep/`git ls-files`/`wc`/`sed`/`head`). Nenhum código, build, teste ou script do alvo foi executado. Lentes REA (binário/runtime) e mimic (tráfego) não executadas: fora do escopo pedido e exigiriam rodar o alvo.
- **Delegação**: leitura feita diretamente pelo coordenador, sem subagentes (regra do brief).
- **Ponto de partida**: rascunho GhostCLI `docs/reverse-engineering/rascunhos-ghost/dioxus.md` (zylos-next), não conferido. Das ~42 afirmações dele, **14 foram corrigidas ou removidas** e as 4 lacunas `[NÃO CONSTA NO RESUMO]` foram preenchidas. Exemplos:
  1. "`dioxus-core` (VirtualDOM e diffing)": neste commit `dioxus-core` é uma fachada de 81 linhas; o VirtualDOM está em `packages/vdom` (`dioxus-vdom`) (`packages/core/src/lib.rs`).
  2. "Desktop via Wry/Tao, WGPU ou Skia": o crate desktop é só webview wry/tao; WGPU/Vello/Skia são backends do renderizador nativo Blitz por features (`packages/native/Cargo.toml`). O "Skia" do README refere-se ao Freya, projeto externo.
  3. "Telemetria pode ser desativada via feature flags": incompleto e enganoso; é opt-out e ligada por padrão, com 4 formas de desligar e envio ao PostHog via proxy (`packages/dx/src/settings.rs`, `logging.rs`).
  4. "forks de `prettier-please`, `kstring`, `cargo-util-schemas`, `home`": só `prettier-please` é fork; os outros três são pins exatos por `rust-version` (`packages/dx/Cargo.toml`).
  5. "SSR com streaming fora de ordem": existe, mas é opt-in (`StreamingMode::Disabled` padrão, `packages/fullstack-server/src/config.rs`).
  6. "Manganis ... eliminando a necessidade de servidores de assets estáticos": não sustentado no código; removido.
  7. "Componentes primitivos expostos pela API": não estão no repo; só o comando `dx components` que puxa de registro git externo.
  8. "Widget Extensions" citado em `plugin/mod.rs`: a fonte real é `Dioxus.toml` (`[[ios.widget_extensions]]`) + `packages/dx/src/config/manifest.rs`.
  9. Fonte falsa "RESUMO DO REPOSITÓRIO" para os 895 `.rs` substituída por `git ls-files` (o número confere); "equipe em tempo integral" marcado (só doc).
  Lacunas preenchidas: persistência (ausente no framework, só em exemplos), isolamento de webview (devtools/menu de contexto; CSP não encontrada), a11y (feature `accessibility` no nativo), multiagente (ausente em código; só `AGENTS.md`/`.devin`).
- Acrescentado o que o rascunho não tinha: crate `oracle` e fuzzer estruturado, `cli-harnesses`, protocolo `DevserverMsg`, lista de comandos `dx`, macros HTTP de server functions, `unsafe` medido, ausência de cargo-deny/audit, desatualização de `AGENTS.md` e descrições de crates erradas.

## Funcionalidades marcantes

- **Hot-patch de Rust em runtime (Subsecond)**: chamadas desviadas por uma jump table global (`AtomicPtr` para `JumpTable` vazada), atualizada pelo dev server com endereços do binário em execução (`packages/subsecond/subsecond/src/lib.rs`, docstring linhas 48-56 e ~273; `packages/dx/src/build/link.rs`).
- **`asset!()` por link sections**: a macro emite símbolo com hash do asset em seção do linker que a CLI lê e processa (`packages/manganis/manganis-macro/src/asset.rs`, `linker.rs`).
- **Server functions com verbos HTTP e extratores só do servidor** (`#[get]`/`#[post]`/... com `auth: AuthCookie` na assinatura), sobre axum (`packages/fullstack-macro/src/lib.rs`, `examples/07-fullstack/server_functions.rs`).
- **Renderer oracle + fuzzer estruturado do VirtualDOM**: mock DOM implementando `WriteMutations` e fuzz libFuzzer/Mutatis comparando aplicação incremental com rebuild fresco (`packages/oracle/src/lib.rs`, `packages/fuzz/README.md`).
- **Manifesto unificado de permissões e extensões nativas** em `Dioxus.toml`, mapeado para AndroidManifest/Info.plist, com widget extensions iOS (`packages/dx/src/config/manifest_mapper.rs`, `examples/01-app-demos/geolocation-native-plugin/Dioxus.toml`).
- **FFI nativo por macro** `#[manganis::ffi]` com plugin Kotlin/Swift de exemplo (`packages/manganis/manganis-macro/src/ffi.rs`, `examples/01-app-demos/geolocation-native-plugin/`).
- **Renderizador nativo com backends trocáveis** (Vello GPU/CPU, Skia, raster pixels/softbuffer) sobre Blitz (`packages/native/Cargo.toml`).
- **Prune de cache de CI por fingerprint lida** (`.github/actions/prune-cargo-target/action.yml`, `mark.js`, `prune.js`).
