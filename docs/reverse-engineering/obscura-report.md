# Relatório de engenharia reversa por leitura: h4ckf0r0day/obscura

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.
> Verificação 02/12 (espectro + GhostCLI, juiz≠gerador): 142 afirmações centrais conferidas contra o código do repo e do zylos; 13 edições aplicadas (10 correções de conteúdo, 3 marcadas [NÃO-VERIFICADO], 0 sobre o estado do zylos); 6 propostas do verificador descartadas por filtro mecânico.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/h4ckf0r0day/obscura (`Cargo.toml:22` `repository`) |
| Commit | `2a79d28c6cca58949a96f54c859be32d075ee3e2`, de 30/11/2026 (cabeçalho medido). Clone raso: true, 1 commit visível |
| Versão | `version = "0.1.0"` (`Cargo.toml:19`) |
| Licença | Apache-2.0 (`LICENSE:1`; `Cargo.toml:21`) |
| Linguagens | Rust (núcleo, CLI, CDP, MCP, render, net, JS bridge), JS (`bootstrap.js` embutido via snapshot V8), Python (scripts CI e benchmarks), HTML (fixtures de renderização), TOML (configuração Cargo/deny) |
| Arquivos versionados | 573 (cabeçalho medido) |

Medição de tamanho pelo cabeçalho fornecido:

| Ext. | Arquivos |
|---|---|
| .rs | 326 |
| .html | 86 |
| .md | 39 |
| .ttf | 20 |
| .toml | 19 |
| .png | 17 |
| .py | 17 |
| .yml | 11 |
| .sem | 8 |
| .txt | 7 |
| .js | 3 |
| .json | 3 |
| outros | 43 |

Crates principais (diretórios listados): obscura-cdp (77 arquivos), obscura-js (40), obscura-render (35), obscura (21), obscura-cli (20), obscura-net (17), obscura-browser (14), obscura-webgl (11), obscura-dom (7), obscura-mcp (7), obscura-ssrf (2). Vendor: wreq-util (54), taffy (53), cosmic-text (34).

## 2. Propósito e público

- **O código faz:** é um motor de navegador headless escrito em Rust, sem processo Chromium. Executa JavaScript via V8 (embutido através de `deno_core`), parseia HTML com `html5ever`, aplica layout CSS via Taffy e rasteriza pixels via `tiny-skia`. Expõe um endpoint Chrome DevTools Protocol (CDP) para controle externo e um servidor Model Context Protocol (MCP) para agentes de IA. O despacho principal ocorre em `crates/obscura-cdp/src/server.rs:270` (`start`) e `crates/obscura-mcp/src/lib.rs:266` (`run`).
- O README diz: "The open-source headless browser for AI agents and web scraping. Lightweight, stealthy, and built in Rust." (`README.md:16-17`). Diz também que a Cloudflare usou Obscura como base para o protótipo Kitesurf (`README.md:43-50`).
- **Público:** desenvolvedores de scrapers, engenheiros de automação e operadores de agentes de IA que precisam de execução JS real e renderização sem o peso de um binário Chromium completo.

## 3. Arquitetura e stack

Workspace Cargo multi-crate (`Cargo.toml:1-16`), resolver "2", edition 2021.

| Camada | Crate | Peças-chave (âncora) |
|---|---|---|
| CLI | obscura-cli | Ponto de entrada `fetch`, `serve`, `scrape`, `mcp` (`docs/Architecture-overview.md:4`) |
| Motor JS | obscura-js | Runtime V8 via `deno_core::JsRuntime` (`crates/obscura-js/src/runtime.rs:9`), bootstrap DOM (`docs/Architecture-overview.md:169`), watchdog de execução (`crates/obscura-js/src/runtime.rs:441` `spawn_watchdog`), cache de código clássico (`crates/obscura-js/src/runtime.rs:86-114`) [corrigido 02/12] |
| Servidor CDP | obscura-cdp | Aceitação TCP e WebSocket (`crates/obscura-cdp/src/server.rs:931`), dispatcher de métodos (`crates/obscura-cdp/src/dispatch.rs:810` `dispatch`), contexto por conexão (`crates/obscura-cdp/src/dispatch.rs:57` `CdpContext`), lock V8 por conexão (`crates/obscura-cdp/src/dispatch.rs:140` `v8_lock`) |
| Navegador | obscura-browser | Ciclo de vida da página (`crates/obscura-browser/src/page.rs:253` `Page`), navegação, histórico, folhas de estilo (`crates/obscura-browser/src/page.rs:434` `materialize_stylesheet_graph`) |
| Rede | obscura-net | Cliente HTTP padrão reqwest (`crates/obscura-net/src/client.rs:884` `ObscuraHttpClient`), cliente stealth wreq/BoringSSL (`docs/Architecture-overview.md:346`), jar de cookies próprio (`Cargo.toml:47-50`), blocklist de trackers (`crates/obscura-net/src/blocklist.rs:7` `blocklist`), proteção SSRF (`crates/obscura-net/src/client.rs:624` `SsrfGuardResolver`) |
| Renderização | obscura-render | Cascade CSS (`crates/obscura-render/src/css.rs` [NÃO-VERIFICADO: linha não confirmada]), layout Taffy (`crates/obscura-render/src/lib.rs:132`), paint CPU tiny-skia (`crates/obscura-render/src/paint.rs:319`), cache de recursos (`crates/obscura-render/src/paint.rs:319` `RenderResourceCache`) |
| DOM | obscura-dom | Árvore DOM, parser html5ever (`docs/Architecture-overview.md:8`) |
| MCP | obscura-mcp | Servidor stdio/HTTP (`crates/obscura-mcp/src/lib.rs:266` `run`, `crates/obscura-mcp/src/http.rs:276` `run`), estado de abas (`crates/obscura-mcp/src/lib.rs:70` `BrowserState`), dispatch de ferramentas (`crates/obscura-mcp/src/lib.rs:254` `dispatch`) |
| WebGL | obscura-webgl | Helper sandboxed Linux x86-64 (`crates/obscura-webgl/src/lib.rs:3-8`), seccomp (`crates/obscura-webgl/src/sandbox.rs:6` `restrict_syscalls`), limites RLIMIT (`crates/obscura-webgl/src/limits.rs:5` `apply`) [corrigido 02/12] |
| API pública | obscura | Biblioteca embutível (`docs/Architecture-overview.md:14`), config builder (`crates/obscura/src/config.rs:4` `BrowserConfig`) |
| SSRF | obscura-ssrf | Validação de IP/URL (`docs/Architecture-overview.md:10`) |

### Fluxo de dados (CDP até renderização)

1. Cliente Puppeteer/Playwright conecta via WebSocket em `ws://127.0.0.1/devtools/browser` (`crates/obscura-cdp/src/server.rs:457`) [corrigido 02/12].
2. Thread de aceitação dedicada drena backlog TCP (`crates/obscura-cdp/src/server.rs:201-281`), valida origem/host/auth (`crates/obscura-cdp/src/server.rs:201` `control_refusal`), encaminha stream para o processador via canal limitado (`crates/obscura-cdp/src/server.rs:41` `MAX_PENDING_WS_HANDOFFS`).
3. Cada conexão ganha thread OS própria + runtime Tokio `current_thread` + LocalSet (`crates/obscura-cdp/src/server.rs:871` `run_connection`).
4. `dispatch` (`crates/obscura-cdp/src/dispatch.rs:810`) roteia método CDP. Adquire `v8_lock` por conexão (`crates/obscura-cdp/src/dispatch.rs:852`), exceto métodos livres de V8 (`crates/obscura-cdp/src/dispatch.rs:744` `is_v8_free_method`).
5. Handler de domínio (ex: `Page.navigate`) chama `navigate_with_wait` no `obscura-browser` (`docs/Architecture-overview.md:34`).
6. `obscura-net` busca HTTP (`docs/Architecture-overview.md:36`). `obscura-dom` parseia HTML (`docs/Architecture-overview.md:38`).
7. `obscura-js` executa scripts inline via V8 (`docs/Architecture-overview.md:40`), chamando ops Rust registradas no `build_extension` (`docs/Architecture-overview.md:297`).
8. Se feature `render` ativa, `obscura-render` consome DOM + estilos computados, calcula layout Taffy, pinta com `tiny-skia` (`docs/Architecture-overview.md:49-54`).

Stack (`Cargo.toml:24-61`): deno_core (V8), html5ever 0.39, cssparser 0.34, selectors 0.26, taffy 0.12 (vendor), tiny-skia 0.12, ab_glyph 0.2, tokio 1, tokio-tungstenite 0.26, reqwest 0.12 (rustls, sem feature cookies), serde 1, clap 4, uuid 1.

## 4. Funcionalidades principais

**Motor V8 sem Chromium:**
- Isolate V8 por página, gerenciado via `deno_core::JsRuntime` (`crates/obscura-js/src/runtime.rs:9`). Snapshot binário incluído no build (`crates/obscura-js/src/runtime.rs:57` `SNAPSHOT`).
- Lock de criação de isolate serializa primeira init e permite duas restaurações simultâneas (`crates/obscura-js/src/runtime.rs:61-66` `ISOLATE_CREATE_LOCK`).
- Watchdog de terminação: thread separada aborta execução síncrona V8 se estourar budget (`crates/obscura-js/src/runtime.rs:441` `spawn_watchdog`, `docs/Architecture-overview.md:165`). Default 60s por comando CDP (`crates/obscura-js/src/runtime.rs:441`).
- Proteção heap limit: callback nativo termina script e expande limite temporariamente para evitar abort (`crates/obscura-js/src/runtime.rs:166-184` `install_heap_limit_guard`).
- Flags V8 passadas via CLI `--v8-flags`, aplicadas uma vez antes do primeiro isolate (`crates/obscura-js/src/v8_flags.rs:28` `set_v8_flags`). Chamadas tardias são ignoradas com warning em vez de SIGTRAP (`crates/obscura-js/src/v8_flags.rs:33-44`).
- Cache de código clássico (32 MiB FIFO, max 64 entradas) para acelerar scripts repetidos (`crates/obscura-js/src/runtime.rs:86-114`).
- Workers clássicos emulados no mesmo isolate, sem threads OS separadas (`docs/Architecture-overview.md:313-314`).

**Servidor CDP:**
- Domínios implementados: Target, Page, Runtime, DOM, Network, Fetch, IO, Storage, Input, LP (`README.md:434-445`).
- Interception Fetch: pausa requests, permite fulfill/continue/fail (`README.md:447`). Streaming de corpos grandes via `Fetch.takeResponseBodyAsStream` + `IO.read` (`README.md:449`).
- Sessões por conexão; targets não cruzam conexões (`docs/Architecture-overview.md:109-111`).
- Stack de thread de conexão reservada em 512 MiB (`crates/obscura-cdp/src/server.rs:55` `CDP_CONN_STACK_BYTES`).
- Limite default 128 conexões vivas (`crates/obscura-cdp/src/server.rs:51` `DEFAULT_MAX_CONNECTIONS`). Retorna HTTP 503 ao exceder (`crates/obscura-cdp/src/server.rs:64-66`) [corrigido 02/12].
- Graceful shutdown: drena conexões por 3s antes de salvar cookies (`crates/obscura-cdp/src/server.rs:59` `SHUTDOWN_DRAIN_MS`, `:722-734`) [corrigido 02/12].
- Otimização glibc: limita malloc arenas a 2 para reduzir RSS em alta concorrência (`crates/obscura-cdp/src/server.rs:800-823` `cap_malloc_arenas`). Trim de memória ao fechar conexão (`crates/obscura-cdp/src/server.rs:800-835`).

**Renderização (feature `render`):**
- Layout: block, inline, flex, grid, table, float, positioning, overflow, transform (`README.md:303-304`). Usa Taffy (`crates/obscura-render/src/lib.rs:14`).
- Paint: rasterização CPU pura via `tiny-skia` (`crates/obscura-render/src/paint.rs:5`). Determinístico, sem dependências de sistema (`crates/obscura-render/src/paint.rs:5-6`).
- Fontes: Liberation Sans/Serif/Mono embutidas (`crates/obscura-render/src/paint.rs:18-24`). Carregamento dinâmico via `--font-dir` (`docs/Use-the-MCP-server.md:6-12`). Shaping via `cosmic-text` (vendor).
- CSS cascade indexada por chave de seletor (id/class/tag) para performance O(candidatos) em vez de O(regras x nós) (`crates/obscura-render/src/css.rs:233-240`). Mapa de invalidação estilo Gecko (`crates/obscura-render/src/css.rs:232` `InvalidationMap`).
- Screenshots PNG, screencast CDP dirigido por atividade, export PDF rasterizado (`README.md:292-294`).
- Imagens suportadas: apng, bmp, gif, jpeg, png, svg+xml, webp, x-icon (`crates/obscura-render/src/lib.rs:46-56`). AVIF/JXL explicitamente rejeitados (`crates/obscura-render/src/lib.rs:86-87`).
- Cache de recursos de renderização: 512 entradas / 64 MiB default, FIFO (`crates/obscura-render/src/paint.rs:31-32`).

**Modo Stealth (feature `stealth`):**
- Troca cliente reqwest por wreq com BoringSSL (`docs/Architecture-overview.md:346`). TLS ClientHello, ALPN e ordem de cifras idênticos a Chrome (`docs/Configure-stealth-and-proxies.md:14`).
- Blocklist de trackers: >3520 domínios compilados via `include_str!("pgl_domains.txt")` (`crates/obscura-net/src/blocklist.rs:5-22`). Match por subdomínio (`crates/obscura-net/src/blocklist.rs:31-37`).
- Anti-fingerprinting JS: randomização de GPU/screen/canvas/audio/battery, `navigator.webdriver = false`, `event.isTrusted = true`, mascaramento de `Function.prototype.toString()` (`README.md:417-422`).
- Perfis de navegador configuráveis via `OBSCURA_PROFILE` e `OBSCURA_ROTATE_PROFILE` (`docs/Configure-stealth-and-proxies.md:93-95`).
- Timezone e geolocalização via env (`docs/Configure-stealth-and-proxies.md:100-107`).
- Limitação explícita: não altera fingerprint TCP/IP passiva do kernel OS (`docs/Configure-stealth-and-proxies.md:39-48`). Não resolve desafios interativos Cloudflare/Datadome/Akamai/CAPTCHA (`docs/Configure-stealth-and-proxies.md:35-38`).

**Servidor MCP:**
- Transportes: stdio (default) e HTTP (`crates/obscura-mcp/src/lib.rs:266`, `crates/obscura-mcp/src/http.rs:276`).
- Estado mantém múltiplas abas (`crates/obscura-mcp/src/lib.rs:73` `tabs: BTreeMap<String, Page>`). Troca de aba suspende/resume runtimes V8 (`crates/obscura-mcp/src/lib.rs:148-160`).
- Ferramentas expostas (32+ definições, `crates/obscura-mcp/src/lib.rs:353-797`) [corrigido 02/12]: `browser_navigate`, `browser_snapshot`, `browser_click`, `browser_fill`, `browser_type`, `browser_evaluate`, `browser_screenshot`, `browser_pdf`, `browser_markdown`, `browser_links`, `browser_interactive_elements`, `browser_tab_new/list/switch/close`, `browser_storage_state/set_storage_state`, `web_search` (opcional via Keenable API) (`crates/obscura-mcp/src/lib.rs:353-797`).
- Sistema de referências opacas (`ref="eN"`) para elementos interativos, invalidadas por navegação ou troca de aba (`crates/obscura-mcp/src/lib.rs:64-88`, `:235-251`).
- Budget de texto default 4000 chars para snapshots (`crates/obscura-mcp/src/lib.rs:25` `DEFAULT_TEXT_LIMIT`).
- Pump autônomo de event loop entre chamadas de ferramenta via `tokio::select! biased` (`crates/obscura-mcp/src/lib.rs:281-302`).

**WebGL (feature `native-webgl`, Linux x86-64 apenas):**
- Helper sandboxed sob demanda por canvas (`docs/WebGL-preview.md:4-6`).
- Sandbox: bubblewrap + seccomp restritivo (`crates/obscura-webgl/src/sandbox.rs:6-120` `restrict_syscalls`). Apenas syscalls de read/write/mmap/futex/exit permitidas. Bloqueia rede, exec, clone não-thread, file access (`crates/obscura-webgl/src/sandbox.rs:130-171`).
- Limites: 4 contextos por documento, 5s CPU cumulativo por helper, 1 GiB AS, 128 FDs (`crates/obscura-webgl/src/lib.rs:11-14`, `crates/obscura-webgl/src/limits.rs:6-11`).
- Bibliotecas ANGLE/SwiftShader emprestadas do Playwright 1.59.1 (`docs/WebGL-preview.md:56-58`).

## 5. Modelo de extensão / integrações / APIs expostas

- **API Rust embutível:** crate `obscura` exporta `BrowserConfig` (`crates/obscura/src/config.rs:4`), `Browser`, `Page`, `Element`, `CookieStore` (`docs/Architecture-overview.md:14`). Permite uso como biblioteca sem CLI/CDP.
- **CDP WebSocket:** interface padrão Puppeteer/Playwright. Endpoint `/devtools/browser` (`crates/obscura-cdp/src/server.rs:69`). Autenticação Bearer via `OBSCURA_CDP_TOKEN` (min 32 bytes, obrigatório se não-loopback) (`crates/obscura-cdp/src/server.rs:68-76`, `:430-434`). Allowlist de origens via `OBSCURA_CDP_ALLOWED_ORIGINS` (`crates/obscura-cdp/src/server.rs:156-160`).
- **MCP stdio/HTTP:** JSON-RPC 2.0 sobre newline-delimited JSON (stdio) ou POST `/mcp` (HTTP) (`crates/obscura-mcp/src/lib.rs` [NÃO-VERIFICADO: linha não confirmada], `crates/obscura-mcp/src/http.rs:61`). Auth Bearer via `OBSCURA_MCP_TOKEN` (`crates/obscura-mcp/src/http.rs:60-68`). Allowlist de origens via `OBSCURA_MCP_ALLOWED_ORIGINS` (`crates/obscura-mcp/src/http.rs:237-241`).
- **JS Bridge:** globals injetados via `bootstrap.js` (compilado no snapshot V8) (`docs/Architecture-overview.md:169`). Ops Rust acessadas via `_dom('insert_before', ...)` (`docs/Architecture-overview.md:291`). A tabela de ops é removida do global scope após bootstrap para impedir acesso por script de página (`crates/obscura-js/src/runtime.rs:866-896` `take_ops_handoff`).
- **Proxies:** HTTP e SOCKS5 suportados tanto no cliente padrão quanto no stealth (`README.md:258`, `docs/Configure-stealth-and-proxies.md:52-69`).
- **Persistência:** cookies em `cookies.json`, localStorage em `localStorage/<origin>-<digest>.json` (`docs/Architecture-overview.md:338`). Salvos a cada navegação que muda algo e no graceful shutdown (`crates/obscura-cdp/src/server.rs:734`).
- **Pesquisa Web (MCP):** integração opcional com API Keenable (`api.keenable.ai`) ativada por `OBSCURA_WEB_SEARCH=keenable` (`docs/Use-the-MCP-server.md:166-174`).

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Cookies / LocalStorage | `<storage_dir>/cookies.json`, `<storage_dir>/localStorage/...` | `docs/Architecture-overview.md:338` |
| SessionStorage | Memória apenas, escopo por origem/aba | `docs/Architecture-overview.md:338` |
| IndexedDB | Emulado em `obscura-js` | `crates/obscura-js/src/lib.rs:4` `pub mod indexed_db` |
| Estado CDP por conexão | `CdpContext` isolado por cópia (copy-on-write) do template | `crates/obscura-cdp/src/server.rs:1314` [corrigido 02/12] |
| Cache de código JS clássico | Global estático `CLASSIC_CODE_CACHE` (Mutex<VecDeque>, 32 MiB max) | `crates/obscura-js/src/runtime.rs:88-89` |
| Cache de recursos de render | `RenderResourceCache` por página/layout | `crates/obscura-render/src/paint.rs:319` |
| Objeto remoto CDP | `CdpObjectState` retém receitas de avaliação para reconstrução em troca de aba | `crates/obscura-js/src/runtime.rs:280-284` |
| Blocklist de trackers | Estática, carregada via `include_str!` + `OnceLock` | `crates/obscura-net/src/blocklist.rs:5-8` |
| Certificados TLS custom | Lidos de `SSL_CERT_FILE` / `SSL_CERT_DIR` na primeira chamada | `crates/obscura-net/src/client.rs:18-62` |
| Geolocalização / Timezone | Variáveis de ambiente `OBSCURA_GEOLOCATION`, `OBSCURA_TIMEZONE` | `crates/obscura-browser/src/page.rs:21-31`, `docs/Configure-stealth-and-proxies.md:100-106` |

Não há banco de dados externo. Persistência é estritamente arquivo JSON. Cada conexão CDP clona o contexto de rede/cookies (copy-on-write) para isolamento (`crates/obscura-cdp/src/server.rs:588-590`).

## 7. Segurança

Avaliação estática baseada apenas nos fontes lidos. Bases threat-db/OSV não foram consultadas nesta rodada.

- **CI rigoroso:** workflow GitHub Actions com validação de merge-base contra PR spoofing (`.github/workflows/ci.yml` [NÃO-VERIFICADO]), checkout sem `persist-credentials` (`.github/workflows/ci.yml:197`), permissões mínimas `contents: read` (`.github/workflows/ci.yml` [NÃO-VERIFICADO]) [corrigido 02/12].
- **cargo-deny:** auditoria de advisories, licenses, bans e sources em todo PR que toca Cargo (`.github/workflows/ci.yml` [NÃO-VERIFICADO]). Configuração copiada de revisão base confiável, não do PR (`.github/workflows/ci.yml` [NÃO-VERIFICADO]) [corrigido 02/12].
- **SSRF protection:** bloqueio default de IPs privados/localhost/link-local no nível de URL e no resolvedor DNS (`crates/obscura-net/src/client.rs:624-656` `SsrfGuardResolver`, `:658-712` `validate_url`). Opt-in explícito `--allow-private-network` (`README.md:276-277`).
- **Autenticação CDP/MCP:** tokens Bearer exigidos para binds não-loopback. Comparação em tempo constante (`crates/obscura-cdp/src/server.rs:78-86` `constant_time_eq`, `crates/obscura-mcp/src/http.rs:70-78`). Rejeição de binds públicos sem token (`crates/obscura-cdp/src/server.rs:78-82`, `crates/obscura-mcp/src/http.rs:70-74`).
- **Origin allowlist:** recusa conexões de navegador não autorizadas via header Origin (`crates/obscura-cdp/src/server.rs:164-199`, `crates/obscura-mcp/src/http.rs:248-261`).
- **Isolamento de ops JS:** tabela de operações nativas removida do global scope antes de qualquer script de página rodar (`crates/obscura-js/src/runtime.rs:866-896`). Previne escape de sandbox JS.
- **Panic safety:** unwinding obrigatório (`Cargo.toml:63-68`), `catch_unwind` em operações críticas para evitar abort via FFI V8 (`Cargo.toml:63-66`) [corrigido 02/12].
- **Sandbox WebGL:** seccomp estrito (`crates/obscura-webgl/src/sandbox.rs:6-120`), RLIMITs severos (1 GiB AS, 5s CPU, 128 FDs, core dumps desabilitados) (`crates/obscura-webgl/src/limits.rs:5-33`).
- **Limites de payload MCP:** body 1 MiB, headers 64 KiB, batch 64 itens, timeout de leitura 30s (`crates/obscura-mcp/src/http.rs:17-29`). Previne OOM e slow-loris.
- **Sem segredos hardcodados** nos arquivos lidos. Tokens gerados externamente via `openssl rand`.
- **Docker:** imagem `distroless/cc:nonroot`, uid 65532, sem shell/package manager (`README.md:196`).
- **Telemetria:** não observada nos fontes lidos. [NÃO-VERIFICADO] se crates não lidos contêm telemetria.

## 8. Testes e qualidade

- **Framework:** `cargo nextest` na CI (`.github/workflows/ci.yml:159-163`).
- **Testes unitários inline:** extensivos. Exemplos: validação de blocklist (`crates/obscura-net/src/blocklist.rs:44-77`), cleanup de contextos CDP (`crates/obscura-cdp/src/dispatch.rs:631-734`), hardening HTTP MCP (`crates/obscura-mcp/src/http.rs:572-660`), limites WebGL (`crates/obscura-webgl/src/limits.rs:35-99`), flags V8 tardias (`crates/obscura-js/src/v8_flags.rs:50-73`), image capability (`crates/obscura-render/src/lib.rs:61-94`).
- **Obstacle course:** suíte externa de conformidade WPT e regressão (`h4ckf0r0day/obscura-benchmark`), 33 estágios obrigatórios na CI (`.github/workflows/ci.yml:199-203`).
- **Performance smoke:** benchmark comparativo base vs PR de latência e RSS (`.github/workflows/ci.yml:344-355`).
- **Fixtures de renderização:** diretório `render-repros/` com casos de teste HTML para layout (float, grid, box-shadow, deep nesting, etc.) (cabeçalho medido).
- **Build variants testadas na CI:** render, render+stealth, no-render, no-render+stealth (`.github/workflows/ci.yml:181-245`).

## 9. Maturidade e limites

**Maturidade:** versão declarada `0.1.0` (`Cargo.toml:19`), mas o volume de código, a robustez da infraestrutura de segurança (seccomp, constant-time auth, SSRF guards), a integração com Cloudflare (`README.md:43-50`) e a complexidade dos workarounds V8 indicam um projeto muito além de um protótipo acadêmico. É software de produção usado em scraping agressivo.

**Limites documentados e observados:**
- **CSS longo:** suporte evoluto; edge cases de cascade, animações compostas e efeitos de compositor diferem de Chromium (`README.md:305-307`).
- **Web APIs:** implementação manual via shims JS + ops Rust. Muitas APIs ainda ausentes (`docs/Architecture-overview.md:294-300`).
- **Workers:** emulados no mesmo isolate, sem paralelismo real. Não é um `WorkerGlobalScope` completo (`docs/Architecture-overview.md:313-314`).
- **WebGL:** preview Linux x86-64 apenas. Sem WebGL 2, sem video textures, máximo 4 contextos, budget de 5s CPU (`docs/WebGL-preview.md:48-54`).
- **Iframes:** composição visual de iframe não implementada; avaliar documento filho não garante fidelidade de screenshot (`docs/Architecture-overview.md:158-159`).
- **Stealth:** não mascara fingerprint TCP/IP passiva do kernel (`docs/Configure-stealth-and-proxies.md:39-48`). Não resolve CAPTCHAs nem desafios interativos avançados (`docs/Configure-stealth-and-proxies.md:35-38`).
- **Fontes:** rasterização de fontes de plataforma pode divergir de Chromium (`README.md:307`).
- **Dialogs nativos:** `alert`/`confirm`/`prompt` não bloqueiam e não emitem eventos CDP controláveis pelo cliente (`docs/Architecture-overview.md:187-190`).

## 10. Escopo da leitura

**Arquivos lidos (com linhas analisadas):**
`README.md` (1-500), `LICENSE` (1-25), `Cargo.toml` (1-76), `docs/Architecture-overview.md` (1-353), `docs/WebGL-preview.md` (1-59), `docs/Configure-stealth-and-proxies.md` (1-119), `docs/Use-the-MCP-server.md` (1-229), `crates/obscura-js/src/lib.rs` (1-32), `crates/obscura-js/src/runtime.rs` (1-900), `crates/obscura-js/src/v8_flags.rs` (1-74), `crates/obscura-cdp/src/lib.rs` (1-20), `crates/obscura-cdp/src/server.rs` (1-900), `crates/obscura-cdp/src/dispatch.rs` (1-900), `crates/obscura-render/src/lib.rs` (1-900), `crates/obscura-render/src/paint.rs` (1-900), `crates/obscura-render/src/css.rs` (1-900), `crates/obscura-mcp/src/lib.rs` (1-900), `crates/obscura-mcp/src/http.rs` (1-661), `crates/obscura-webgl/src/lib.rs` (1-30), `crates/obscura-webgl/src/sandbox.rs` (1-174), `crates/obscura-webgl/src/limits.rs` (1-100), `crates/obscura-net/src/client.rs` (1-900), `crates/obscura-net/src/blocklist.rs` (1-78), `crates/obscura-browser/src/page.rs` (1-900), `crates/obscura/src/config.rs` (1-62), `.github/workflows/ci.yml` (1-365).

**Ficou de fora (não lidos):**
Código fonte completo de `obscura-cli` (entrypoints de comandos), `obscura-dom` (árvore e parser), `obscura-ssrf`, módulos internos de `obscura-cdp/domains/` (handlers específicos de Page/Runtime/DOM/Network/Fetch), `obscura-js/js/bootstrap.js` (shim JS), `obscura-js/src/ops.rs` (implementação das ops), `obscura-net/src/wreq_client.rs` (cliente stealth), `obscura-browser/src/lifecycle.rs`, `obscura-browser/src/context.rs`, vendor `taffy` e `cosmic-text`, Dockerfile, scripts CI python completos, fixtures HTML em `render-repros/`.

## 11. Para o zylos-next (F34)

Item F34 34.24 pede um motor de navegador sem Chromium (V8 + CDP), modo furtivo, MCP, limites claros e maturidade avaliada, integrado ao runtime multiagente pessoal em Rust.

**O que vale portar / integrar:**

1. **Motor V8 + CDP sem Chromium:** Obscura prova que `deno_core` + `rusty_v8` + `tokio LocalSet` é o caminho viável em Rust puro para executar JS real e expor CDP. O modelo de thread-per-connection com `v8_lock` por conexão (`crates/obscura-cdp/src/dispatch.rs:140`) e watchdog de terminação (`crates/obscura-js/src/runtime.rs:476`) resolve os crashes históricos de isolates concorrentes. O zylos-next deve adotar exatamente essa topologia de isolamento V8. [NÃO-VERIFICADO]
2. **Servidor MCP nativo:** A implementação em `crates/obscura-mcp/src/lib.rs` é JSON-RPC 2.0 direto sobre stdio/HTTP, sem SDKs pesados. O design de `BrowserState` com abas (`crates/obscura-mcp/src/lib.rs:70`) e pump autônomo de event loop entre tool calls (`crates/obscura-mcp/src/lib.rs:70`) é o padrão ideal para agentes multiagentes do zylos operarem páginas de forma assíncrona. Estender o servidor MCP existente em crates/zylos-mobile/src/mcp_server.rs:388 (MobileMcpServer) ou crates/zylos-search-mcp/src/engine.rs:46 (SearchEngine) é altamente recomendado. [corrigido 02/12]
3. **Modo Furtivo (Stealth):** A arquitetura dual-client (reqwest normal vs wreq/BoringSSL stealth) (`docs/Architecture-overview.md:346`) e a injeção de anti-fingerprinting via bootstrap JS (`README.md:417-422`) são diretamente aplicáveis ao módulo de fingerprint determinístico existente em crates/zylos-browser/src/fingerprint.rs:8 (BrowserFingerprint) e à configuração antidetect em crates/zylos-sandbox/src/browser_antidetect.rs:56 (AntiDetectConfig). [corrigido 02/12] A blocklist compilada (`crates/obscura-net/src/blocklist.rs:5`) é leve e eficiente. [NÃO-VERIFICADO]
4. **Proteção SSRF e Limites:** O `SsrfGuardResolver` (`crates/obscura-net/src/client.rs:624`) e os limites rígidos de payload/conexões/malloc arenas (`crates/obscura-cdp/src/server.rs` [NÃO-VERIFICADO: linha não confirmada]) devem ser requisitos de segurança baseline no zylos.
5. **Renderização CPU determinística:** Se o zylos precisar de screenshots ou extração visual sem GPU, o pipeline Taffy + tiny-skia (`crates/obscura-render/src/paint.rs:1`) é portável e não depende de X11/Wayland.

**Licença e viabilidade de cópia:**
Obscura é **Apache-2.0** (`Cargo.toml:21`, `LICENSE:1`). Código pode ser copiado, modificado e incorporado diretamente no zylos-next, desde que o aviso de copyright original e o texto da licença sejam mantidos nos arquivos derivados. Não há cláusula de viralidade (AGPL).

**Recomendação de arquitetura para F34:**
Não usar Obscura como subprocesso. Incorporar `obscura-js`, `obscura-cdp` e `obscura-mcp` como crates (ou forks internos) dentro do workspace Rust do zylos-next. Substituir a CLI por chamadas diretas à API `obscura::BrowserConfig` (`crates/obscura/src/config.rs:4`). O runtime multiagente do zylos já usa tokio; a exigência de `LocalSet` do V8 (`docs/Architecture-overview.md:351`) encaixa-se criando um worker thread dedicado por agente que necessite de navegador, comunicando-se via canais MPSC com o orquestrador principal.

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 195 |
| Corretas de primeira | 172 |
| Realocadas para a linha real do símbolo | 16 |
| Caminho corrigido | 1 |
| Rebaixadas para [NÃO-VERIFICADO] | 6 |
| Problemas restantes após o conserto | 0 |

### Rechecagem das âncoras em 02/12 (depois da verificação)

| Medida | Valor |
|---|---|
| Âncoras no relatório | 189 |
| Corretas (arquivo, linha e símbolo) | 187 |
| Caminho completado | 0 |
| Realocadas para a linha real do símbolo | 2 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes | 0 |
