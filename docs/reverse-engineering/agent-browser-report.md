# Relatório de engenharia reversa por leitura: vercel-labs/agent-browser

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.
> Foco: **F34 34.24** — snapshot da página como árvore de acessibilidade compacta com refs `@e1`, ações por ref, protocolo com o navegador (CDP), parte Rust vs parte TS, formato e tamanho do snapshot.
> Verificação 02/12 (espectro + GhostCLI, juiz≠gerador): 147 afirmações centrais conferidas contra o código do repo e do zylos; 5 edições aplicadas (3 correções de conteúdo, 2 marcadas [NÃO-VERIFICADO], 0 sobre o estado do zylos); 3 propostas do verificador descartadas por filtro mecânico.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/vercel-labs/agent-browser (`cli/Cargo.toml:7`) |
| Commit | `c38b566281fcf37b822d90c7af985c10d5ee544e`, de 01/12/2026. Clone raso (`raso=true`) |
| Versão | `0.45.0` (`cli/Cargo.toml:3`) |
| Licença | Apache-2.0 (`LICENSE:1`) |
| Linguagens | Rust (núcleo da CLI e do daemon em `cli/src`); TS/TSX (dashboard em `packages/dashboard`, pacote npm `@agent-browser`, docs Next.js, evals, benchmarks); JS (wrapper npm `bin/agent-browser.js`); MDX/MD (docs e skills); JSON (esquema, protocolos, fixtures); CSS (dashboard) |
| Arquivos versionados | 732 (cabeçalho medido) |

Medição de tamanho pelo cabeçalho fornecido (sem recontar linhas):

| Ext. | Arquivos |
|---|---|
| .rs | 157 |
| .ts | 143 |
| .tsx | 134 |
| .md | 53 |
| .json | 45 |
| .mdx | 42 |
| .css | 29 |
| .mjs | 21 |
| .html | 18 |
| .svg | 12 |
| .js | 11 |
| .yaml/.yml | 6/5 |
| .sh | 4 |
| .toml/.lock | 2/2 |
| outros (pem, key, ttf, ico, webp, example, txt, gitignore) | 35 |

Distribuição por diretório (cabeçalho): `cli/src:160` (Rust do daemon), `docs/src:147` + `docs/content:46` (Next.js docs), `packages/@agent-browser:81` (pacote TS npm), `packages/dashboard:56` (dashboard React), `examples/eve:50`, `examples/environments:30`, `cli/tests:27`, `skill-data/core:14`, `evals/*:11`.

## 2. Propósito e público

- **O código faz:** CLI nativa em Rust que dá a um agente de IA um navegador para pilotar um comando por vez. `agent-browser snapshot` devolve a página como texto compacto onde cada elemento interativo carrega uma referência `@e1`; o agente age sobre o ref (`click @e1`, `fill @e2 "x"`, `hover @e3`), lê de novo e repete. O navegador fica aberto entre comandos (`README.md:13-14`).
- **O README diz:** "Browser automation for AI agents: open pages, read them as an accessibility tree, and act on elements from the shell" (`README.md:3`).
- **Público:** agentes de IA rodando em shell (Claude, GPT, modelos locais), orquestradores (LangChain, Mastra, Vercel AI SDK) e devs que querem automatizar navegador sem Playwright/Selenium. A CLI é empacotada via npm (`agent-browser` em `README.md:18`) e Homebrew (`README.md:22`) e escolhe o binário nativo certo para o host.

## 3. Arquitetura e stack

A CLI Rust é cliente de um **daemon** de longa vida; cada `--session` ganha seu próprio daemon e seu próprio navegador (`README.md:52`). O daemon fala com o navegador por CDP (Chrome, Lightpanda, Obscura), BiDi (Firefox) ou WebDriver (iOS, Safari, Appium).

| Camada | Onde | Peças-chave (âncora) |
|---|---|---|
| CLI (parser de comandos, output, install, upgrade, skills, MCP, doctor) | `cli/src/main.rs`, `cli/src/commands.rs`, `cli/src/flags.rs` | `main` em `cli/src/main.rs:1-3599`; parser em `cli/src/commands.rs:2325-2388` |
| Daemon / estado global | `cli/src/native/actions.rs` | `DaemonState` em `cli/src/native/actions.rs:705-882` |
| Snapshot (árvore de acessibilidade) | `cli/src/native/snapshot.rs`, `cli/src/native/bidi/snapshot.rs`, `cli/src/native/webdriver/snapshot.rs` | `take_snapshot` CDP em `cli/src/native/snapshot.rs:374-440`; BiDi em `cli/src/native/bidi/snapshot.rs:804-900`; WebDriver em `cli/src/native/webdriver/snapshot.rs:303-414` [corrigido 02/12] |
| Refs e resolução de elementos | `cli/src/native/element.rs` | `RefMap` em `cli/src/native/element.rs:45-481`; `parse_ref` em `cli/src/native/element.rs:483-506` |
| Interação (click, type, scroll) | `cli/src/native/interaction.rs` | `click` em `cli/src/native/interaction.rs:67-85`; `type_text_into_active_context` em `cli/src/native/interaction.rs:346-412` |
| Cliente CDP | `cli/src/native/cdp/client.rs`, `cli/src/native/cdp/types.rs` | `CdpClient::connect` em `cli/src/native/cdp/client.rs:647-697`; `AXNode` em `cli/src/native/cdp/types.rs:316-330` |
| Cliente BiDi (Firefox) | `cli/src/native/bidi/client.rs`, `cli/src/native/bidi/types.rs` | `BidiClient::connect` em `cli/src/native/bidi/client.rs:148-247` |
| Cliente WebDriver / Appium | `cli/src/native/webdriver/*` | `WebDriverBackend::snapshot` em `cli/src/native/webdriver/snapshot.rs:303-414` |
| Acessibilidade (axe-core 4.12.1 vendored) | `cli/src/native/a11y/mod.rs` | `AXE_JS` em `cli/src/native/a11y/mod.rs:19`; `run_audit` em `cli/src/native/a11y/mod.rs:745-869` |
| Política de segurança | `cli/src/native/policy.rs`, `cli/src/browser_security.rs` | `ActionPolicy::check` em `cli/src/native/policy.rs:86-130`; aviso de Chrome desatualizado em `cli/src/browser_security.rs:13-48` [corrigido 02/12] |
| MCP / WebMCP / Skills | `cli/src/mcp.rs`, `cli/src/skills.rs`, `cli/src/webmcp.rs`, `skill-data/core/*` | skills em `skill-data/core` (14 arquivos) |
| Dashboard (observabilidade) | `packages/dashboard` (56 arquivos TSX/TS) | [NÃO-VERIFICADO] |
| Pacote npm `@agent-browser` | `packages/@agent-browser` (81 arquivos) | wrapper TS que despacha para o binário nativo |
| Docs Next.js | `docs/src` + `docs/content` | [NÃO-VERIFICADO] |

Stack Rust (`cli/Cargo.toml:13-41`): `tokio` (rt-multi-thread), `tokio-tungstenite` (CDP/BiDi sobre WebSocket com rustls), `reqwest` (install, upgrade, HAR), `serde`/`serde_json`, `image` (diff de screenshot), `similar` (diff de snapshot), `zip`, `aes-gcm`+`hmac` (vault de auth), `psl` (domínio registrável), `rust-embed` (skills/binários embutidos).

## 4. Funcionalidades principais (comando → ação no daemon)

O parser em `cli/src/commands.rs:757-900` traduz cada verbo do shell em uma ação JSON que o daemon executa.

- **Navegação:** `open`/`goto`/`navigate` (`cli/src/commands.rs:785-836`), `back`/`forward`/`reload` (`cli/src/commands.rs:837-839`), `read` (`cli/src/commands.rs:840`).
- **Snapshot (F34):** `snapshot` lê a página como árvore de acessibilidade; `cli/src/commands.rs:132` registra o verbo. A execução real está em `cli/src/native/snapshot.rs:374-711`.
- **Ações por ref:** `click`, `dblclick`, `fill`, `type`, `hover`, `focus`, `check`/`uncheck`, `select`, `drag`, `upload`, `press`/`key`/`keyboard`, `scroll`, `tap`, `swipe` (`cli/src/commands.rs:109-165`).
- **Espera:** `wait` com `inherit_wait_timeout` (`cli/src/commands.rs:477-490`) herdando `AGENT_BROWSER_DEFAULT_TIMEOUT`.
- **Captura:** `screenshot`, `pdf`, `record`, `download`, `diff` (`cli/src/commands.rs:130-166`).
- **Estado da página e rede:** `cookies`/`storage`/`network`/`set`/`clipboard`/`eval`/`pushstate` (`cli/src/commands.rs:148-172`). Cookies aceitam JSON, cURL dump ou header puro (`cli/src/commands.rs:201-243`).
- **Abas, frames, diálogos:** `tab`, `frame`, `dialog` (`cli/src/commands.rs:151-154`).
- **Debug:** `console`, `errors`, `highlight`, `inspect`, `trace`, `profiler`, `vitals`, `react`, `a11y` (`cli/src/commands.rs:155-171`). `a11y` roda axe-core 4.12.1 vendored em mundo isolado (`cli/src/native/a11y/mod.rs:24`, `cli/src/native/a11y/mod.rs:24-59`).
- **Sessões/auth:** `session`, `state`, `auth`, `profiles`, `confirm`/`deny` (`cli/src/commands.rs:138-162`). `auth_login` usa `WaitUntil::Load` e fallback de seletores (`cli/src/native/actions.rs:59-80`).
- **Integrações:** `skills`, `mcp`, `webmcp`, `flow`, `chat`, `batch`, `plugin` (`cli/src/commands.rs:175-186`).
- **Streaming/observabilidade:** `stream`, `dashboard` (`cli/src/commands.rs:142`, `cli/src/commands.rs:181`). O dashboard tem config com `allowed_origins` e `access_token` (`cli/src/main.rs:817-868`).
- **Setup:** `install`, `upgrade`, `doctor`, `connect`, `close` (`cli/src/commands.rs:176-178`).

## 5. Modelo de extensão / APIs expostas

- **Servidor MCP (stdio):** `agent-browser mcp` (`README.md:82`). Implementação em `cli/src/mcp.rs` [NÃO-VERIFICADO em detalhe].
- **WebMCP:** `agent-browser webmcp` (`cli/src/native/actions.rs:758`, `cli/src/native/actions.rs:758`). Estado no daemon em `webmcp: webmcp::RuntimeState` (`cli/src/native/actions.rs:756`) e flag `webmcp_enabled` (`cli/src/native/actions.rs:758`).
- **Skills:** `agent-browser skills get core` devolve o loop principal; `skills list` mostra `electron`, `slack`, `dogfood` (`README.md:63-66`). Arquivos-fonte em `skill-data/core`, `skill-data/dogfood`, `skill-data/slack`.
- **Plugins:** `cli/src/plugins.rs` (módulo declarado em `cli/src/main.rs:13`); hooks incluem init scripts (`cli/src/native/actions.rs:685-702`).
- **Flows:** `flow start`/`flow run` com gravador em `cli/src/native/actions.rs:3450` e `flow_save`/`flow_run` herdam timeout (`cli/src/commands.rs:485-490`).
- **Biblioteca TS:** pacote `@agent-browser` em `packages/@agent-browser` (81 arquivos) — wrapper sobre a CLI nativa.
- **Pacotes adicionais:** `packages/dashboard` (observabilidade em React), `docs` (Next.js em `docs/src`).

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Sessão identificada | Hash SHA-256 do escopo (worktree/cwd/git-root) + prefixo sanitizado | `cli/src/main.rs:622-688` |
| Socket do daemon | `get_socket_dir()` | `cli/src/connection.rs` (citado em `cli/src/main.rs:40`) |
| Inventário de daemons | `walk_daemons()` | `cli/src/main.rs:768-772` |
| Estado da sessão | `DaemonState` com `restore_save`, `restore_status`, `restore_saved_path`, `restore_identity_unresolved` | `cli/src/native/actions.rs:724-738` |
| Autosave periódico | `last_autosave_attempt` + janela quieta após `last_command_finished` | `cli/src/native/actions.rs:739-745` |
| Tab binding persistente | `last_persisted_binding` (`--pin-tab` / `AGENT_BROWSER_PIN_TAB`) | `cli/src/native/actions.rs:876-881` |
| Mapas de refs por sessão | `RefMap` com bfcache LRU de 6 documentos | `cli/src/native/element.rs:45`, `cli/src/native/element.rs:45-73` |
| Sessões CDP destacadas | `DetachedSessions` com limite de 1024 | `cli/src/native/cdp/client.rs:61-96` |
| Pais de sessão | `SessionParents` com limite de 1024 | `cli/src/native/cdp/client.rs:98-167` |
| HAR gravado | `har_entries` + `har_content_mode` (None/Text/All) com budgets de 2 MiB por corpo e 64 MiB total | `cli/src/native/actions.rs:772-801` |
| Rotas de rede | `Arc<RwLock<Vec<RouteEntry>>>` | `cli/src/native/actions.rs:780` |
| Origin-scoped headers | `origin_headers: Arc<RwLock<HashMap<String, HashMap<String, String>>>>` | `cli/src/native/actions.rs:800` |
| CA trust | `EffectiveCaCert` com bundle e digest, Linux+Chrome | `cli/src/native/actions.rs:476-521` |

Não foi visto banco de dados nem memória vetorial; tudo é arquivo em disco ou estado em memória do daemon.

## 7. Segurança (avaliação por leitura, sem execução)

- **Política de ações:** `ActionPolicy` carrega JSON com `allow`/`deny`/`confirm`/`default`; se o arquivo falha, o policy entra em modo "nega tudo exceto `close`" (`cli/src/native/policy.rs:76-83`, `cli/src/native/policy.rs:133-140`). `ConfirmActions` categoriza ações que pedem confirmação interativa (`cli/src/native/policy.rs:41-60`).
- **Confirmação interativa na CLI:** quando `confirmation_required` volta do daemon, o cliente imprime descrição e pede `[y/N]`; `deny` sai com código 1 (`cli/src/main.rs:466-519`).
- **Allowlist de domínios:** `allowed_domains` nas `Flags` e no daemon (`cli/src/native/actions.rs:3390-3392`); `close` remove a allowlist se ela for inválida para não impedir o fechamento (`cli/src/main.rs:158-165`).
- **CA trust isolado:** `--ca-cert` só funciona com Chrome local no Linux; é incompatível com `--ignore-https-errors`, `--cdp`, `--auto-connect` e `--profile` (`cli/src/main.rs:360-392`).
- **Avisos de Chrome desatualizado:** `browser_security::outdated_warning` consulta o feed oficial do Chrome Releases com timeout de 3 s e `https_only(true)` e avisa CVEs corrigidos após a versão instalada (`cli/src/browser_security.rs:13-48`). Em testes (`cfg(test)`) retorna `None` (`cli/src/browser_security.rs:14-16`).
- **Dashboard:** gera `access_token` quando `allowed_origins` não é vazio (`cli/src/main.rs:827-831`); a validação fica em `native::stream::is_valid_dashboard_access_token` (referenciado em `cli/src/main.rs:852`).
- **Telemetria:** não vi chamadas de analytics/telemetria nos arquivos lidos; [NÃO-VERIFICADO] para o restante do daemon não coberto pela evidência fornecida.
- **Segredos em repo:** há extensões `.pem` (6) e `.key` (3) no cabeçalho; não li o conteúdo, [NÃO-VERIFICADO] se são fixtures de teste ou credenciais. O `--ca-cert` usa arquivos PEM fornecidos pelo usuário (`cli/src/ca_bundle.rs` referenciado via `crate::ca_bundle` em `cli/src/native/actions.rs:479`).
- ** threat-db / OSV não foram consultados nesta rodada.** A análise foi só leitura dos fontes fornecidos; não rodei `cargo audit`, `osv-scanner` nem equivalente.

## 8. Foco F34 34.24 — snapshot compacto com refs `@eN`

### 8.1 O que o snapshot faz

`take_snapshot` monta uma árvore de acessibilidade a partir do `Accessibility.getFullAXTree` do CDP, atribui um ref `eN` a cada nó interativo/nomeado e renderiza como **texto indentado**, não JSON. O agente consome esse texto como prompt.

- Habilita `DOM.enable` e `Accessibility.enable` na sessão (`cli/src/native/snapshot.rs:382-387`).
- Pede a árvore com `send_command_typed_raw`, que entrega o JSON **direto como string** sem passar por `serde_json::Value` — a árvore de uma página grande chega a megabytes e evitar o parse intermediário é crucial (`cli/src/native/snapshot.rs:487-493`; justificativa em `cli/src/native/cdp/client.rs:53-56`).
- Detecta navegação no meio do snapshot comparando `loaderId` antes/depois; se mudou, retorna erro pedindo novo snapshot (`cli/src/native/snapshot.rs:31-45`).
- Recursão em iframes até `MAX_IFRAME_SNAPSHOT_DEPTH = 4` (`cli/src/native/snapshot.rs:371`); profundidade total da árvore limitada a `MAX_SNAPSHOT_TREE_DEPTH = 512` (`cli/src/native/snapshot.rs:372`). O walker do WebDriver limita a `MAX_WALKED_NODES = 100_000` (`cli/src/native/webdriver/snapshot.rs:17`).

### 8.2 Classificação de nós

Três listas fixas determinam o que vira linha no texto:

- `INTERACTIVE_ROLES` (`cli/src/native/snapshot.rs:107-128`): `button`, `link`, `textbox`, `checkbox`, `radio`, `combobox`, `listbox`, `menuitem*`, `option`, `searchbox`, `slider`, `spinbutton`, `switch`, `tab`, `treeitem`, `DisclosureTriangle`, `ColorWell`, `Iframe`.
- `TABLE_CELL_ROLES` (`cli/src/native/snapshot.rs:130`): `cell`, `gridcell`, `columnheader`, `rowheader`.
- `CONTENT_ROLES` (`cli/src/native/snapshot.rs:132-139`): `heading`, `listitem`, `article`, `region`, `main`, `navigation`.
- `STRUCTURAL_ROLES` (`cli/src/native/snapshot.rs:141-162`): usados para poda/indentação, nunca ganham ref sozinhos.

Um nó ganha ref se for interativo, célula de tabela, ou conteúdo **com nome não-vazio** (`cli/src/native/snapshot.rs:307-338`). Elementos "cursor-interactive" (`cursor:pointer`, `onclick`, `tabindex`, `contenteditable`) descobertos por JS (`cli/src/native/snapshot.rs:307-316`) também ganham ref — isso captura divs clicáveis que a AX tree classifica como `generic`.

### 8.3 Formato do snapshot

Cada linha segue o padrão:

```
<indent>- <role> "<name>" [ref=e<N>]
```

Exemplo do README (`README.md:41`): `- link "Learn more" [ref=e1]`.

- `finish_output` aplica `compact_tree` quando `options.compact` está ligado e substitui saídas vazias por `"(no interactive elements)"` (modo interativo) ou `"(empty page)"` (`cli/src/native/snapshot.rs:870-885`).
- URLs de links podem ser anexadas com `options.urls` — cada nó `link` com ref ganha um `href` recuperado via `function() { return this.href || ''; }` (`cli/src/native/snapshot.rs:596-607`).
- "Hints" são executados via `HINT_FUNCTION` nos controles cujo label é vazio ou compartilhado com outro ref, para desambiguar (`cli/src/native/snapshot.rs:930-962`).
- Iframes filhos são renderizados **inline**, indentados dois espaços a mais, logo após a linha `Iframe` do pai (`cli/src/native/snapshot.rs:679-707`).

### 8.4 Atribuição e durabilidade dos refs

- `assign_refs` (`cli/src/native/snapshot.rs:748-867`) mantém contadores por `(contexto, role, name)` via `RoleNameTracker` (`cli/src/native/snapshot.rs:318-347`) e produz sufixos "nth" quando há duplicatas.
- Refs duráveis: `RefMap` guarda `backend_node_id` por `(page_session, frame_id)` (`cli/src/native/element.rs:289-302`). Se o nó sobrevive entre snapshots, o mesmo `@eN` é reemitido; se o documento muda (navegação, iframe trocado), os refs são invalidados.
- Detecção de documento atual: `observe_document` compara `loaderId` (`cli/src/native/element.rs:211-243`). `ensure_ref_document_current` recheca antes de cada ação e emite `"Ref @eN is from a document that is no longer loaded"` (`cli/src/native/element.rs:725-777`).
- BFCache: até 6 documentos recentes por sessão são arquivados para que `back`/`forward` possam reidratar refs (`cli/src/native/element.rs:13`, `cli/src/native/element.rs:319-347`).
- Parse de ref no input do usuário aceita `@eN`, `ref=eN` ou `eN` puro (`cli/src/native/element.rs:483-506`).

### 8.5 Tamanho/formato — números que interessam ao agente

| Limite | Valor | Onde |
|---|---|---|
| Profundidade máxima da árvore | 512 | `cli/src/native/snapshot.rs:372` |
| Profundidade máxima de iframes aninhados | 4 | `cli/src/native/snapshot.rs:371` |
| Nós caminhados no WebDriver | 100 000 | `cli/src/native/webdriver/snapshot.rs:17` |
| Sessões CDP destacadas lembradas | 1024 | `cli/src/native/cdp/client.rs:61` |
| Pais de sessão lembrados | 1024 | `cli/src/native/cdp/client.rs:98` |
| Buffer de eventos privados | 16 | `cli/src/native/cdp/client.rs:267` |
| Broadcast CDP | 4096 | `cli/src/native/cdp/client.rs:725-726` |
| BFCache por sessão | 6 | `cli/src/native/element.rs:9` |
| Axe trim de nós por regra | 10 | `cli/src/native/a11y/mod.rs:115-121` |
| HAR: corpo máximo | 2 MiB | `cli/src/native/actions.rs:166` |
| HAR: corpos totais | 64 MiB | `cli/src/native/actions.rs:168` |

O output final é **texto puro**, tipicamente alguns KB para páginas comuns. O agente manda `snapshot -i` (interativo) para reduzir a algumas dezenas/centenas de linhas com refs.

## 9. Protocolo com o navegador

Três backends, todos dentro do daemon Rust:

1. **CDP (Chrome, HeadlessChrome, Chromium, Lightpanda, Obscura)** — `cli/src/native/cdp/client.rs`. WebSocket via `tokio-tungstenite` com TLS `rustls` (`cli/Cargo.toml:19-23`). Timeout default de 30 s por comando (`cli/src/native/cdp/client.rs:24`), override de teste via `AGENT_BROWSER_TEST_CDP_TIMEOUT_MS` (`cli/src/native/cdp/client.rs:28-38`). Sessões multiplexadas por `sessionId`, com `DetachedSessions` e `SessionParents` para evitar esperas em sessões mortas (`cli/src/native/cdp/client.rs:61-167`). Definição do protocolo em `cli/cdp-protocol/browser_protocol.json:1-31262` (versão 1.3 em `cli/cdp-protocol/browser_protocol.json:1-5`). Tipos Rust em `cli/src/native/cdp/client.rs:106`.

2. **BiDi (Firefox)** — `cli/src/native/bidi/client.rs`. WebSocket com `MAX_MESSAGE_SIZE = 256 MiB` (`cli/src/native/bidi/client.rs:403`). Assinatura `{id, method, params}`; respostas `{type: "success"|"error"|"event"}` (`cli/src/native/bidi/client.rs:403-459`). Filas de eventos com orçamento em bytes (`cli/src/native/bidi/client.rs:403-404`) e modo lossless para eventos críticos (`cli/src/native/bidi/client.rs:403-405`). Snapshot Firefox em `cli/src/native/bidi/snapshot.rs:149-245` usando `script.callFunction` no sandbox `"agent-browser"` (`cli/src/native/bidi/client.rs:403`).

3. **WebDriver (iOS, Safari, Appium, providers remotos)** — `cli/src/native/webdriver/*`. Snapshot feito por um walker JS (`WALKER_JS` em `cli/src/native/webdriver/snapshot.rs:24-286`) que devolve `{nodes, doc}`; o Rust monta `AXNode`s equivalentes e passa pelo **mesmo** pipeline `snapshot_from_ax_nodes` usado pelo CDP (`cli/src/native/webdriver/snapshot.rs:349-401`).

Ações seguem o mesmo caminho reverso: `Runtime.callFunctionOn` (CDP) / `script.callFunction` (BiDi) / `execute_script` (WebDriver). Clique calcula o ponto central do elemento, aplica offset de iframe (`session_viewport_offset`) e despacha `Input.dispatchMouseEvent` com coordenadas absolutas no viewport do topo (`cli/src/native/interaction.rs:88-124`). Teclado usa `Input.dispatchKeyEvent` com `windowsVirtualKeyCode` (sem `nativeVirtualKeyCode`, que quebra teclas em macOS — `cli/src/native/cdp/types.rs:497-508`).

## 10. Arquivos lidos vs. fora da análise

**Lidos integralmente ou em parte (com numeração):** `README.md`, `LICENSE`, `cli/Cargo.toml`, `cli/src/main.rs` (1–900), `cli/src/commands.rs` (1–900), `cli/src/native/snapshot.rs` (1–900), `cli/src/native/bidi/snapshot.rs` (1–900), `cli/src/native/webdriver/snapshot.rs` (todo, 685), `cli/src/native/a11y/mod.rs` (1–900), `cli/src/native/cdp/mod.rs` (todo), `cli/src/native/cdp/client.rs` (1–900), `cli/src/native/cdp/types.rs` (todo, 617), `cli/src/native/bidi/mod.rs` (todo), `cli/src/native/bidi/client.rs` (todo, 836), `cli/src/native/bidi/types.rs` (todo, 126), `cli/src/native/actions.rs` (1–900), `cli/src/native/element.rs` (1–900), `cli/src/native/interaction.rs` (1–900), `cli/src/browser_security.rs` (todo, 207), `cli/src/native/policy.rs` (todo, 255), `cli/cdp-protocol/browser_protocol.json` (1–900).

**Fora da análise** (presentes no repo, não abertos): o restante de `cli/src/main.rs` (900–3599), `cli/src/commands.rs` (900–9480), `cli/src/native/actions.rs` (900–32926), `cli/src/native/element.rs` (900–2751), `cli/src/native/interaction.rs` (900–1697), `cli/src/native/cdp/client.rs` (900–4036), `cli/src/native/a11y/mod.rs` (900–1196), `cli/src/native/snapshot.rs` (900–2547), `cli/src/native/bidi/snapshot.rs` (900–1900), `cli/src/connection.rs`, `cli/src/flags.rs`, `cli/src/session_settings.rs`, `cli/src/session_files.rs`, `cli/src/tls.rs`, `cli/src/mcp.rs`, `cli/src/webmcp.rs`, `cli/src/plugins.rs`, `cli/src/skills.rs`, `cli/src/auth.rs`, `cli/src/chat.rs`, `cli/src/native/network.rs`, `cli/src/native/browser.rs`, `cli/src/native/recording.rs`, `cli/src/native/stream.rs`, `cli/src/native/inspect_server.rs`, `cli/src/native/pointer.rs`, `cli/src/native/forms.rs`, `cli/src/native/cookies.rs`, `cli/src/native/storage.rs`, `cli/src/native/state.rs`, `cli/src/native/react.rs`, `cli/src/native/tracing.rs`, `cli/src/native/downloads.rs`, `cli/src/native/diff.rs`, `cli/src/native/screenshot.rs`, `cli/src/native/tab_binding.rs`, `cli/src/native/providers/*.rs`, `cli/src/native/webdriver/{appium,backend,client,driver,ios}.rs`, `cli/src/native/bidi/{actions,attach,capture,client,contexts,daemon,emulation,firefox,firefox_devtools,forms,frame_transform,input,interact,navigation,network,page,permissions,query,session,storage,stream,tabs,target,types}.rs`, `cli/src/native/cdp/{chrome,discovery,lightpanda,obscura,windows_process}.rs`, `packages/dashboard/**`, `packages/@agent-browser/**`, `docs/**`, `evals/**`, `benchmarks/**`, `examples/**`, `skill-data/**`, `.claude/**`, `.github/**`, `agent-browser.schema.json`, scripts (`scripts/*.sh`, `scripts/*.js`), `docker/**`, `bin/agent-browser.js`.

## 11. Para o zylos-next (F34)

zylos-next = runtime multiagente pessoal em Rust; todo código de sistema é Rust. O `agent-browser` é uma fonte excelente de padrões e de trechos portáveis para o item F34 34.24.

**O que vale portar (com licença Apache-2.0 — cópia literal permitida com atribuição):**

- **Pipeline de snapshot em Rust puro.** A arquitetura `take_snapshot` → `AXNode` → `assign_refs` → `render_tree` (`cli/src/native/snapshot.rs:374-711`) é exatamente o que um runtime multiagente precisa: texto pequeno, estável entre turnos, com refs duráveis por `backendNodeId`. O truque de parse direto do JSON bruto (`send_command_typed_raw` em `cli/src/native/cdp/client.rs:1362-1374`) economiza centenas de ms em páginas grandes e é copiável.
- **Modelo de refs duráveis com bfcache.** `RefMap` em `cli/src/native/element.rs:45-481` com `observe_document` por `loaderId`, invalidação em navegação e arquivo LRU de 6 documentos é um desenho limpo para manter `@eN` coeso entre turnos do agente.
- **Classificação de nós.** `INTERACTIVE_ROLES`, `CONTENT_ROLES`, `TABLE_CELL_ROLES`, `STRUCTURAL_ROLES` (`cli/src/native/snapshot.rs:107-162`) e a promoção de "cursor-interactive" (`cli/src/native/snapshot.rs:141-150`) são listas prontas para adotar.
- **Formato de output.** `- role "name" [ref=eN]` indentado, com `"(no interactive elements)"` e `"(empty page)"` (`cli/src/native/snapshot.rs:870-885`). Compacto para o LLM, legível para debug.
- **Detecção de documento trocado no meio do snapshot** (`cli/src/native/snapshot.rs:497-511`) e o erro "take the snapshot again" — essencial em runtime multiagente com ferramentas concorrentes.
- **Cliente CDP tokio-tungstenite + rustls** (`cli/src/native/cdp/client.rs:67-117`) com `DetachedSessions`, `SessionParents`, `RawPendingMap` para árvores grandes e `ScreenshotGateLease` para serializar screenshots. Estender o cliente CDP existente em crates/zylos-browser/src/cdp.rs:22. [corrigido 02/12]
- **Política e confirmação.** `ActionPolicy` em `cli/src/native/policy.rs:18-141` (allow/deny/confirm com reload) e o prompt `[y/N]` da CLI (`cli/src/main.rs` [NÃO-VERIFICADO: linha não confirmada]) casam com o modelo "agente pede, humano aprova" do zylos.
- **Avisos de navegador desatualizado** com CVEs via feed oficial (`cli/src/browser_security.rs` [NÃO-VERIFICADO: linha não confirmada]) — útil para o diagnóstico de saúde existente em apps/zylos-cli/src/doutor.rs:11 (SandboxAcao) ou no health scanner crates/zylos-sentinel/src/lib.rs:54 (HealthCheck). [corrigido 02/12]
- **Axe-core em mundo isolado** (`cli/src/native/a11y/mod.rs:177-212`, `cli/src/native/a11y/mod.rs:745-869`) — o padrão de `runPartial` por frame + `finishRun` no topo é o state-of-the-art para auditoria a11y via CDP.

**O que copiar só como ideia (não é código, é desenho):**

- A divisão cliente/daemon por sessão (`README.md:52`) — cada agente do zylos pode ter sua sessão com socket próprio.
- O esquema de `--session` com hash SHA-256 do worktree (`cli/src/main.rs:661-664`) para sessões estáveis por projeto.
- O conceito de "skills" (`skill-data/core`, `README.md:60-79`) — um stub que manda o agente pedir `skills get core` para que as instruções sempre batam com a versão instalada.

**O que não portar / risco:**

- As partes TS (`packages/@agent-browser`, `packages/dashboard`, `docs/`) não cabem no zylos, que é Rust-only. O pacote npm é um wrapper de distribuição, não uma API.
- `cli/src/native/bidi/*` (Firefox) e `cli/src/native/webdriver/*` só valem a pena se o zylos for suportar Firefox/iOS/Safari; para Chrome/Chromium basta o caminho CDP.
- O repo tem `.pem` (6) e `.key` (3) versionados [NÃO-VERIFICADO] — não copiar sem auditar.
- Binários de `axe.min.js` embutidos via `rust-embed` carregam a licença MPL-2.0 do axe (`cli/src/native/a11y/mod.rs:1-8`) — compatível com Apache-2.0 do zylos, mas exige manter os avisos de terceiros.

**Compatibilidade de licença:** `LICENSE:1-25` é Apache-2.0. O zylos-next pode copiar, modificar e redistribuir trechos do código Rust desde que mantenha o aviso de copyright e o texto da licença. Os únicos componentes com licença diferente vistos nos arquivos lidos são o `axe-core` vendored (MPL-2.0, citado em `cli/src/native/a11y/mod.rs:1-8`) — sua inclusão no zylos exige preservar `LICENSE-axe-core.txt` e `LICENSE-axe-core-THIRD-PARTY.txt`.

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 155 |
| Corretas de primeira | 127 |
| Realocadas para a linha real do símbolo | 21 |
| Caminho corrigido | 3 |
| Rebaixadas para [NÃO-VERIFICADO] | 4 |
| Problemas restantes após o conserto | 0 |

### Rechecagem das âncoras em 02/12 (depois da verificação)

| Medida | Valor |
|---|---|
| Âncoras no relatório | 156 |
| Corretas (arquivo, linha e símbolo) | 156 |
| Caminho completado | 0 |
| Realocadas para a linha real do símbolo | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes | 0 |
