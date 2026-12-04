# OpenHuman: relatório factual de engenharia reversa (lente de repositório)

> Alvo: `github.com/tinyhumansai/openhuman` (pedido como `tinyhumansai/openhuman`; `git remote -v` e `Cargo.toml` `repository = "https://github.com/tinyhumansai/openhuman"` batem, sem redirecionamento) @ `b566c8270ba066034fe8d089bc3eca7b441edbec` (commit de 2026-12-01 15:53:13 +0530, merge do PR #8780).
> Clone lido: `C:/Users/<usuario>/espectro-repos/openhuman` (git `--depth 1`, somente leitura; nenhum código do alvo foi executado).
> Os caminhos abaixo são relativos à raiz do clone. "(só doc)" quer dizer que a afirmação vem de README/doc/comentário e não foi conferida no código que a implementa. `[NÃO-VERIFICADO]` quer dizer que não foi conferida.
> Ressalva estrutural: os 21 submódulos `vendor/tiny*` declarados em `.gitmodules` (medido) **não estão populados** no clone (`vendor/tinyagents` vazio). Toda lógica que mora neles (harness de agente, barramento, motores de memória, sandbox nativo, browser) só é descrita aqui pelo lado do host.
> Escopo: só descrição. Não há comparação com nenhum outro sistema.

## 1. Identificação

| item | valor | fonte |
|---|---|---|
| Nome | OpenHuman, "open-source agent harness" (só doc) | `README.md` linha 4 |
| Versão | workspace `0.64.20`; app desktop `0.64.20`. `CITATION.cff` ainda diz `0.63.1` (desatualizado) | `Cargo.toml` (`[workspace.package]`), `crates/openhuman-app/Cargo.toml`, `CITATION.cff` |
| Licença | `GPL-3.0-only` no workspace; `CITATION.cff` diz `GPL-3.0`; o wrapper npm `packages/npm/package.json` declara `"license": "MIT"` (divergência não explicada no repo) | `Cargo.toml`, `CITATION.cff`, `packages/npm/package.json` |
| Autoria | `tinyhumansai` + "OpenHuman Contributors"; README aponta `@senamakel` como criador (só doc) | `CITATION.cff`, `README.md` |
| Status | "Early beta ... expect rough edges" (só doc) | `README.md` linhas 9, 50 |
| Linguagens | Rust (núcleo, toolchain fixada em `rust-toolchain.toml`), TypeScript/TSX (frontend Vite/React), Swift (plugin PTT iOS), Node `.mjs` (scripts de CI/release) | `git ls-files` |
| Tamanho | 7740 arquivos versionados: 4358 `.rs`, 1054 `.tsx`, 945 `.ts`, 436 `.md`, 249 `.mjs`, 145 `.sh`. Por diretório: `crates` 4497, `app` 2197, `scripts` 432, `tests` 217, `docs` 209 | `git ls-files` (medido) |
| LOC Rust por crate | openhuman-core ≈758,3 mil (3523 arquivos); openhuman-embed ≈43,2 mil; openhuman-tinyhumans ≈39,7 mil; openhuman-app ≈20,4 mil; openhuman-rpc ≈13,2 mil; openhuman-tui ≈9,6 mil; openhuman-cli ≈2,0 mil; openhuman-modules-linked ≈0,3 mil | `git ls-files crates/<x> \| grep .rs \| xargs cat \| wc -l` (medido) |
| Histórico | clone raso (1 commit); cadência não medível. Número de PR (#8780) indica alto volume | `git log -1` |
| Particularidades | `CLAUDE.md` é symlink (modo 120000); diretório `worktrees/` só com `.gitkeep`; `FINDINGS-*.md` de investigações soltos na raiz; `llms.txt`/`llms-full.txt` | `git ls-files -s` |

## 2. Propósito e público

- Declarado: harness de agentes "mais rápido e barato", com a meta "mais de 500 agentes num VPS de $10"; app desktop para pessoas e biblioteca Rust para desenvolvedores (só doc: `README.md` linhas 4, 76, 275).
- Números de performance do README (≈20 s por tarefa de código, 2,6x menos tokens, ≈8x menos memória/CPU, 68 MB de pico, arranque de ≈0,1 s) vêm de benchmark em repositório externo `openhuman-benchmarks` (só doc: `README.md` linhas 88-112, 213, 233-246). Não conferidos.
- Público: usuário final (desktop macOS/Windows/Linux, iOS), desenvolvedor Rust (embedding via `openhuman-embed`), operador self-hosted (Docker/Compose, DigitalOcean, Fly) (`README.md`, `Dockerfile`, `.do/app.yaml`, `.fly/fly.toml`).
- README traduzido em 7 idiomas: árabe, alemão, japonês, coreano, turco, urdu, chinês simplificado (`docs/README.{ar,de,ja-JP,ko,tr,ur-pk,zh-CN}.md`).

## 3. Arquitetura e stack

### 3.1 Cadeia de crates (conferida)
`openhuman-core -> openhuman-embed -> openhuman-tinyhumans -> openhuman-rpc -> {app, cli, tui}`. Cada crate só pode nomear como dependência normal a camada logo abaixo; hosts só nomeiam `openhuman-rpc`; host não pode alcançar `__host`/`core_host`/`openhuman_core::` por caminho; nenhuma camada reexporta a de baixo inteira. Imposto por `scripts/ci/check-crate-chain.mjs` (cabeçalho do script; exit 2 quando não consegue ler as entradas, "refuses to pass vacuously").

| crate | papel (conferido) |
|---|---|
| `openhuman-core` (pacote `openhuman`) | biblioteca com os domínios planos em `src/<domínio>/`. Maiores por nº de arquivos: `agent` 487, `config` 290, `security` 265, `modules` 193, `integrations` 164, `flows` 158, `channels` 158, `core` 157, `platform` 137, `inference` 130, `storage` 127, `tools` 116, `memory` 109, `skills` 103, `mcp` 100, `cron` 95 (medido) |
| `openhuman-embed` | fachada de biblioteca: `Harness`/`HarnessBuilder`, `Access`, `Workspace` (`src/harness/`), `Runtime`/`RuntimeBuilder` (`src/runtime/`) |
| `openhuman-tinyhumans` | transporte para o backend TinyHumans (SDK vendorizado `vendor/tinyhumans-sdk`), login/sessão, e o ranker Jev (feature `jev`) (`crates/openhuman-tinyhumans/Cargo.toml`) |
| `openhuman-rpc` | JSON-RPC 2.0, servidor (router, Socket.IO, `/dev/connect`), boot compartilhado `host::{cli,desktop,tui}`, e o `session_store` em disco (feature `session-store`) (`crates/openhuman-rpc/Cargo.toml`, `AGENTS.md` linha 23) |
| `openhuman-cli` | binários `openhuman-core`, `openhuman-fleet`, `test-mcp-stub`; dono dos testes de integração da raiz (`crates/openhuman-cli/Cargo.toml` `[[bin]]`) |
| `openhuman-tui` | cliente de terminal (`crates/openhuman-tui/`) |
| `openhuman-app` | shell desktop Tauri 2, "Cargo world" próprio excluído do workspace (lockfile e target próprios) para que comandos da raiz não resolvam GTK/WebKit/Tauri (`Cargo.toml` comentário de topo e `exclude`) |
| `openhuman-modules-linked` | ponte só de desenvolvimento que linka crates de módulo no executável; atrás da feature `linked-modules`, fora de qualquer build de produto (`crates/openhuman-modules-linked/Cargo.toml`) |

### 3.2 Desktop e frontend
- Tauri `2.11` com runtime **Wry** (WKWebView/WebView2/WebKitGTK); o manifesto diz que substitui "the removed Chromium/CEF fork" (`crates/openhuman-app/Cargo.toml` linhas 104-107). Restam comentários sobre CEF em `crates/openhuman-app/src/core_process.rs` (constante `CORE_READY_POLL_MS`) e no próprio `Cargo.toml` do app: resíduo da migração.
- O core roda como task tokio dentro do processo Tauri ("no sidecar to leak on Cmd+Q"); HTTP/JSON-RPC em `http://127.0.0.1:<porta>/rpc`, porta padrão 7788; política contra listener antigo (sonda `GET /`, mata processo OpenHuman velho revalidando o PID) (`crates/openhuman-app/src/core_process.rs` linhas 1-20, 121, 933).
- Frontend `app/`: React 19, Redux Toolkit + `redux-persist`, Zustand, assistant-ui, xyflow, recharts, Rive, pixi.js, three, react-joyride, socket.io-client, Sentry (`app/package.json`). 1883 arquivos em `app/src` (medido).

### 3.3 Vendorização
- 21 submódulos `vendor/tiny*` (tinyagents, tinybus, tinymemory, tinymcp, tinysecurity, tinybox, tinycomputer, tinyjuice, tinyvoice, tinywallet, tinychannels, tinystoragedrivers etc.) (`.gitmodules`, medido). O `Cargo.toml` raiz usa tabelas `[patch."https://github.com/tinyhumansai/..."]` para redirecionar dependências git ao caminho vendorizado e garantir um único pacote por trait (ex.: um só `tinytools`/`Tool`).
- Perfis: `release` com thin LTO, 16 codegen units, `strip = "symbols"`, `debug = "line-tables-only"`; perfil `ci` com `opt-level = 1`; `sha2` com `opt-level = 3` mesmo em dev porque a admissão de módulos faz SHA-256 do executável host (`Cargo.toml` linhas 138-162).

## 4. Funcionalidades principais

- **Busca de ferramentas (Jev)**: o core expõe um slot `ToolRanker` process-wide; "the core itself installs none" e, sem ranker, `tool_search` usa BM25; ranker que falha cai para BM25 (`crates/openhuman-core/src/agent/tinyagents/discovery/mod.rs`). O Jev é instalado por `openhuman-tinyhumans` (feature `jev`, ligada por padrão) e é **chamado remotamente** pelo proxy do backend `/agent-integrations/openrouter/systemone` com a credencial do usuário (`crates/openhuman-tinyhumans/Cargo.toml` linhas 16-21, 59-68). A taxa de 86,8% vs 70,5% é (só doc: `README.md` linha 165, `docs/plans/jev-tool-search-baseline.md`).
- **Compressão de resultados (TinyJuice/"tokenjuice")**: adaptador host do módulo TinyJuice com `compress`, ferramentas REPL de consulta (`QuerySource`) e diretório de artefatos (`crates/openhuman-core/src/inference/tokenjuice/mod.rs`); middleware de compressão em `crates/openhuman-core/src/agent/tinyagents/context_wiring.rs` (`compression_middleware`). O vínculo com "RLM" (arXiv 2512.24601) é (só doc: `README.md` linhas 151-155); o termo não aparece nos crates (grep).
- **Módulos nativos sobre barramento**: módulos são `cdylib` de primeira parte que falam a ABI tinybus, baixados de release GitHub fixada, conferidos contra digest compilado e anexados a um broker privado no processo (`crates/openhuman-core/src/modules/README.md`, `modules/mod.rs`, pins sha256 em `modules/registry/records_*.rs`).
- **Memória**: o host liga um motor TinyMemory via `engine::resolve(config)`; motores incluem `cortexdb` (chave no keyring como `memory-cortexdb`) e o hospedado `tinyhumans`; política de consentimento, scrubbing, agendamento e deleção aplicada no host; controllers `openhuman.memory_*` e ferramenta `memory` (`crates/openhuman-core/src/memory/README.md`). Persistência de threads de chat é separada (`threads/store`). Spec: `docs/specs/memory-v2.md`.
- **Browser**: ferramenta `browser` (TinyComputer) baseada em snapshot de **refs de acessibilidade** (`@e1`), tarefas multi-passo com modelo de "rescue", estados `needs_approval`/`checkpoint (always before payment)`; cliques consequentes exigem aprovação do host (`crates/openhuman-core/src/tools/impl/browser/browser.rs` linhas 645-665). A parada antes de pagamento é imposta no módulo TinyComputer `[NÃO-VERIFICADO]` (submódulo ausente); o host testa o estado `checkpoint`/`reason: "payment"` (`browser_task_outcome_tests.rs`).
- **Automação de desktop**: "local opt-in", com confirmação e checagem de listener loopback (`crates/openhuman-core/src/desktop/control/mod.rs`).
- **Outros domínios presentes**: `flows`, `cron`, `channels`, `skills`, `mcp`, `voice` (live via `tinyagents-live`), `web3` (x402 em `tools/impl/network.rs`), `triage`, `agent_registry`, `doctor` (`crates/openhuman-core/src/`, features em `crates/openhuman-core/Cargo.toml`).
- **Modo AgentBox**: `ENV OPENHUMAN_AGENTBOX_MODE=0` no `Dockerfile` (linhas 190-192), descrito como modo marketplace ligado por deployment; doc em `docs/gitbooks/en/developing/agentbox-deployment.md` (só doc).

## 5. Modelo de extensão, integrações e APIs expostas

- **Features do core** (`crates/openhuman-core/Cargo.toml`): default = `media, skills, flows, mcp, channels, http-server, scheduler-gate, file-logging, modules, security-module, inbound-queues, secret-file, legacy-import`; opcionais `voice`, `web3`, `documents`, `hosting`, `inference`, `crash-reporting`, `langfuse`, `storage-{sqlite,file,mongodb,s3,rabbitmq}`. Gates encaminhados 1:1 pela cadeia (`crates/openhuman-tinyhumans/Cargo.toml` comentário de `[features]`), verificados por `scripts/ci/check-feature-forwarding.mjs`.
- **Fontes de módulo**: `release` (padrão, pin + digest), arquivo local, ou `linked` (só dev) (`crates/openhuman-core/src/modules/README.md` tabela de modos; `modules/ops.rs` `resolver()`).
- **API**: JSON-RPC 2.0 em `/rpc`, com bearer; `/health` usado pelo healthcheck (`docker-compose.yml`). Feature `http-server` adiciona router `/v1` compatível com OpenAI e transporte MCP Streamable-HTTP (comentário em `crates/openhuman-core/Cargo.toml` após a linha `default`).
- **Biblioteca embutível**: exemplo `Harness::builder().provider(...).workspace(Workspace::Ephemeral).access(Access::readonly())` (só doc: `README.md` linhas 278-289); os tipos existem em `crates/openhuman-embed/src/harness/{mod,builder,access,workspace}.rs`.
- **Distribuição**: npm `openhuman` com bins `openhuman`/`openhuman-tui` e `postinstall` que baixa binário (`packages/npm/package.json`); também `packages/{arch,deb,homebrew,homebrew-core}`.
- **MCP**: domínio `crates/openhuman-core/src/mcp/` (100 arquivos, medido); testes `tests/mcp_registry_e2e.rs`, `tests/mcp_registry_multi_server.rs`, `tests/mcp_stdio_integration.rs`.
- **Canais**: provedor `relay` em `crates/openhuman-core/src/channels/providers/`; fluxos gerenciados de link Telegram/Discord via contrato `tinychannels` (`crates/openhuman-tinyhumans/Cargo.toml`, comentário `hosted::channel_link`). Fixtures Composio em `tests/fixtures/composio_*.json`.
- **Skills**: desenvolvidas no repositório externo `tinyhumansai/skill-registry`; este repo consome bundles (só doc: `CONTRIBUTING.md` linha 106); feature `skills` = `tinyskills/registry`.
- **Ferramentas de desenvolvimento do próprio repo**: `.claude/agents/` com 13 definições (medido), `.claude/skills/migrate-to-submodule/`, e `.claude/mcp.json` apontando para um MCP **HTTP remoto** de documentação (`https://openhuman.readme.io/mcp`), não um servidor local.
- A2A: nenhuma ocorrência em `crates/` (grep `\ba2a\b`).

## 6. Estado, persistência e memória

- **Storage**: backend sobre as portas `tinystoragedrivers`, URL por `OPENHUMAN_STORAGE_URL` ou `[storage] url` (`crates/openhuman-core/src/config/schema/storage.rs`, `AGENTS.md` linha 19). Drivers sqlite, file, mongodb, s3, rabbitmq como features do core.
- **Session store** em disco (`session_raw/`, `session_db/`, `tinyagents_store/`) na feature `session-store` de `openhuman-rpc`; "alguns caminhos legados ainda caem para arquivos de workspace quando nenhum store está instalado" (`crates/openhuman-rpc/Cargo.toml` linha 52; `AGENTS.md` linha 23).
- **Segredos**: feature default `secret-file` = backend `secrets.enc` do keyring do processo (`crates/openhuman-core/Cargo.toml` linha 581); domínios `security/secret_storage`, `security/keyring_consent`, `credentials/` (inclui OAuth OpenAI em `credentials/openai_oauth/`). `SECURITY.md` diz que o desktop usa o cofre do SO (só doc).
- **Esquema de storage** documentado e checado por CI (`docs/storage-schema.md`, `scripts/ci/check-storage-schema.mjs`).
- **Memória**: ver §4; teste live `tests/memory_cortexdb_live.rs`.
- Frontend persiste estado Redux (`redux-persist` em `app/package.json`).

## 7. Segurança, isolamento e supply-chain

- **RPC**: bearer por lançamento entregue ao servidor embutido em memória (não por variável de ambiente, para não vazar em `/proc/<pid>/environ` ou `ps eww`), exposto ao renderer pelo comando Tauri `core_rpc_token` (`crates/openhuman-app/src/core_process.rs` linhas 80-92). `/dev/connect` só em build debug ou com `OPENHUMAN_DEV_CONNECT=1` (`crates/openhuman-rpc/src/server/dev_connect.rs`; `AGENTS.md` linhas 103-109). Teste `tests/json_rpc_auth_security_e2e.rs`.
- **Aprovação**: `AutonomyLevel` = `ReadOnly | Supervised (default) | Full` (`crates/openhuman-core/src/security/policy/types.rs`). `ApprovalGate` é "o único caminho de aprovação": middleware para toda ferramenta com `external_effect() == true`, persiste pendências no storage e espera `approval_decide` da UI; allowlist "Always allow" em `autonomy.auto_approve` (`crates/openhuman-core/src/security/approval/mod.rs`).
- **Sandbox de execução**: o host monta um plano, TinySecurity admite, TinyBox executa; módulo ausente ou plano recusado nega a execução; rotas `None/Local/Docker/OpenShell/Agent37`; arquivos de credencial do core ficam na deny-list do jail (`crates/openhuman-core/src/sandbox/README.md`, só doc quanto à implementação no submódulo).
- **Outras camadas no core**: `security/prompt_injection/` (triagem antes de modelo/ferramenta), `security/egress/` ("o que sai, para onde, por quê"), `security/scrub.rs`, `security/audit.rs`, `security/tool_gates/` (`crates/openhuman-core/src/security/`). Corpora de redação com lacunas conhecidas: `tests/fixtures/security-redaction-{corpus,extended-corpus,known-gaps}.json`.
- **Limite declarado dos módulos**: um módulo carregado compartilha espaço de endereço, privilégios e domínio de crash; deadlines e panics capturados contêm mau comportamento comum, "not a segfault"; "os gates de ABI, manifesto e digest decidem o que é admitido, nunca o que é seguro" (`crates/openhuman-core/src/modules/README.md` linhas 21-32).
- **Supply-chain de módulos**: sha256 fixados por plataforma em `crates/openhuman-core/src/modules/registry/records_*.rs`; o estágio `modules` do `Dockerfile` baixa e confere com `scripts/release/stage-modules.mjs`; a reverificação em tempo de carga é feita pelo `tinybus::module::Resolver` (`modules/ops.rs` linha 1) `[NÃO-VERIFICADO]` (submódulo ausente). Pins também checados por `scripts/ci/check-module-pins.mjs`; dependência `tinyjevclient` fixada por `rev`.
- **Container**: usuário não-root UID/GID 10001 (`Dockerfile` linhas 135-138); compose com `read_only: true`, `no-new-privileges`, `cap_drop: ALL` + `CHOWN/SETUID/SETGID` justificados em comentário, `tmpfs`, `mem_limit` 4g e `cpus` 2.0 configuráveis, healthcheck em `/health`, core em `0.0.0.0:7788` dentro do contêiner (`docker-compose.yml`).
- **Política**: reporte por e-mail, ack típico em 5 dias úteis, safe harbor (só doc: `SECURITY.md`). `.oss-scanner/` é configuração de **inscrição** no scanner externo da Anthropic (PR de inscrição citado, aceitação não garantida), com threat model e Dockerfile (`.oss-scanner/README.md`), não uma ferramenta própria.

## 8. Observabilidade, testes, CI e maturidade

- **Observabilidade**: Sentry no shell Tauri (DSN via `option_env!("OPENHUMAN_TAURI_SENTRY_DSN")`, `crates/openhuman-app/Cargo.toml` linhas 191-196), no frontend (`@sentry/react`, `@sentry/vite-plugin`) e no core (feature `crash-reporting`); upload de símbolos `scripts/upload_sentry_symbols.sh`, verificação `scripts/release/verify-sentry-sourcemaps.mjs`. Langfuse como feature do core e do TUI. Log em arquivo (`file-logging`). Teste `tests/observability_smoke.rs`.
- **Testes**: 14330 anotações `#[test]`/`#[tokio::test]` em `crates/` + `tests/` (medido por grep); 1822 arquivos `*_tests.rs` em `crates/` (medido); `tests/` com 153 `.rs` e 63 fixtures (medido); `crates/openhuman-embed/tests/` 98 arquivos; `scripts/__tests__/` 86 arquivos; `app/test/` 182 arquivos (medido). Nenhum teste foi executado.
- **Regras de teste**: testes Rust nunca inline, sempre `<module>_tests.rs` irmão; cobertura de linhas alteradas com limiar de 80% no "CI Lite" (só doc: `AGENTS.md` linhas 158-175).
- **CI**: 25 workflows em `.github/workflows/` (medido): `ci-fast-hosted`, `ci-full`, `ci-gate`, `ci-lanes`, `pr-quality`, `test`, e2e (Playwright, agent-review), `android-compile`, `ios-compile`, `ios-appstore`, `build-desktop`, `module-bundle`, `security-browser-egress`, `security-native`, releases staging/production/packages. Dependabot em `.github/dependabot.yml` (não é workflow).
- **Meta-CI**: 60 entradas em `scripts/ci/` (medido), incluindo `check-crate-chain`, `check-module-boundaries`, `check-feature-forwarding`, `check-storage-bypass` (com `storage-bypass-baseline.json`), `check-test-ownership`, `check-process-statics`, `check-saas-ambient`, `check-security-module-dependencies`, `check-submodule-monotonic`, `workflow-contract.mjs`.
- **Hooks**: husky pre-push exige `ripgrep` (só doc: `CONTRIBUTING.md` linha 44).
- **Maturidade**: early beta (só doc); auditorias de dependência datadas em `docs/dep-audit/` (2026-09-19, 2026-10-11).

## 9. Limitações e lacunas observadas

- Submódulos `vendor/` não presentes no clone: harness, barramento, memória, sandbox nativo e browser só observáveis pelo lado host.
- `openhuman-fleet` é supervisor **processo-por-usuário** + proxy reverso; o próprio arquivo diz que o MVP não roda tenants sob usuários/contêineres distintos e "não é uma fronteira de segurança multi-tenant de produção" (`crates/openhuman-cli/src/bin/fleet.rs` linhas 1-25). A tese "500 agentes num processo" refere-se ao uso como biblioteca (só doc).
- Módulos compartilham processo e domínio de crash (§7).
- Jev depende de backend remoto e credencial TinyHumans; sem a feature ou sem login, só BM25 (§4).
- Mobile: o manifesto diz "iOS-only" e bloqueio de outros alvos, mas declara dependências para Android (QR apenas; PTT retorna `NotSupported`, sem Kotlin) e há workflow `android-compile.yml` e `scripts/release/upload-android-to-play.sh` (`app/src-tauri-mobile/Cargo.toml` linhas 10-11, 42-46; `packages/tauri-plugin-ptt/src/lib.rs`).
- Fallback legado do session store para arquivos de workspace (§6); dívida de storage bypass rastreada em baseline (`scripts/ci/storage-bypass-baseline.json`, `storage-bypass-relocations.json`).
- Divergência de licença (GPL-3.0-only vs npm MIT) e `CITATION.cff` desatualizado (§1).
- WSL clássico com X11 sem suporte no desktop (só doc: `CONTRIBUTING.md` linha 103).
- Revisão de skills "where possible" (só doc: `SECURITY.md` linha 51).

## 10. Lentes executadas e skips

- **Lente executada**: só a de repositório (leitura estática com Read/Grep/`git ls-files`/`git grep`/`wc`/`sed`/`head`). Nenhum código, build, teste ou script do alvo foi executado. Lentes REA (binário/runtime) e mimic (tráfego) não executadas: fora do escopo pedido e exigiriam rodar o alvo.
- **Delegação**: leitura feita diretamente pelo coordenador, sem subagentes, conforme o brief.
- **Ponto de partida**: rascunho GhostCLI `docs/reverse-engineering/rascunhos-ghost/openhuman.md` (zylos-next), não conferido. Das ≈85 afirmações dele, **17 foram corrigidas ou removidas** e as lacunas `[NÃO CONSTA NO RESUMO]` foram preenchidas (conteúdo do `CITATION.cff`, política de aprovação, motores de memória, provedores de canal). Exemplos:
  1. "Jev, um modelo minúsculo" sugeria componente local: o core não instala ranker nenhum; o Jev vem de `openhuman-tinyhumans` e é chamado via proxy remoto do backend, com BM25 como fallback.
  2. "Tool de varredura OSS próprio (`.oss-scanner/`)": é configuração de inscrição num scanner externo, sem aceitação garantida.
  3. "MCP local do próprio repo (`.claude/mcp.json`)": é um MCP HTTP remoto de documentação.
  4. "~217 arquivos de testes de integração Rust em `tests/`": 217 é o total de arquivos; são 153 `.rs` e 63 fixtures.
  5. "Módulos com digest verificados novamente no carregamento" e "isolamento de falhas do barramento": a reverificação está no `tinybus` (ausente, `[NÃO-VERIFICADO]`) e o próprio README dos módulos diz que segfault não é contido.
  6. "`openhuman-fleet` para operação de frota": é supervisor processo-por-usuário em MVP, declaradamente não é fronteira multi-tenant.
  7. Fontes erradas: features `channels/flows/skills/mcp/web3/inbound-queues` atribuídas a `crates/openhuman-app/Cargo.toml` estão em `crates/openhuman-core/Cargo.toml`; `storage-s3/rabbitmq` não são só do TUI; Langfuse não é só do TUI; Dependabot não é workflow; "sem CEF" ganhou a ressalva dos resíduos de CEF.
- Também removidos: citação a "resumo do repositório" como fonte, e a linha sobre benchmark contra outro produto (fora do escopo: sem comparação).

## Funcionalidades marcantes

1. **Cadeia de crates imposta por script**: core → embed → tinyhumans → rpc → hosts, sem atalho por caminho nem reexportação em bloco, com exit 2 se não conseguir ler as entradas (`scripts/ci/check-crate-chain.mjs`, `Cargo.toml`).
2. **Módulos nativos `cdylib` com pin sha256 por plataforma**, carregados num broker no mesmo processo, com a honestidade explícita de que digest decide admissão, não segurança (`crates/openhuman-core/src/modules/README.md`, `modules/registry/records_*.rs`, `Dockerfile` estágio `modules`).
3. **Bearer RPC por lançamento mantido fora do ambiente do processo** e política contra listener antigo que revalida PID antes de matar (`crates/openhuman-app/src/core_process.rs`).
4. **Gate único de aprovação** para toda ferramenta com efeito externo, com pendência persistida e retomada pela UI; autonomia padrão `Supervised` (`crates/openhuman-core/src/security/approval/mod.rs`, `security/policy/types.rs`).
5. **Sandbox planejado em duas etapas** (TinySecurity admite um plano de uso único, TinyBox executa; ausência de módulo nega), com backends local, Docker, OpenShell e Agent37 (`crates/openhuman-core/src/sandbox/README.md`).
6. **Browser por refs de acessibilidade** com tarefas multi-passo, modelo de resgate e estado `checkpoint` antes de pagamento (`crates/openhuman-core/src/tools/impl/browser/browser.rs`).
7. **Busca de ferramentas plugável** (slot `ToolRanker` process-wide, BM25 de base, Jev remoto opcional) (`crates/openhuman-core/src/agent/tinyagents/discovery/mod.rs`, `crates/openhuman-tinyhumans/Cargo.toml`).
8. **Meta-CI extensa**: 60 scripts/baselines em `scripts/ci/` e testes dos próprios scripts em `scripts/__tests__/` (86 arquivos, medido).
