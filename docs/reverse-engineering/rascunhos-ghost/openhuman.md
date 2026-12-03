<!-- rascunho GhostCLI; modelo: z-ai/glm-5.3; repo openhuman @ b566c8270ba066034fe8d089bc3eca7b441edbec 2026-12-01 15:53:13 +0530; resumo 148313 chars; gerado em 2026-12-02T11:43:56.346Z; NAO conferido no codigo -->
# Relatório de Engenharia Reversa — Repositório `openhuman`

## 1. Identificação

- Nome do projeto: **OpenHuman**, descrito como "the fastest, cheapest, most efficient open-source agent harness" (`README.md`).
- Repositório GitHub: `tinyhumansai/openhuman`; criador apontado como `@senamakel` (`README.md`).
- Licença: **GPL-3.0-only** (`Cargo.toml`); o pacote npm em `packages/npm/package.json` declara `"license": "MIT"`, divergência constatada entre os arquivos [NÃO CONSTA NO RESUMO] quanto à resolução dessa divergência.
- Versão do workspace Rust: `0.64.20` (`Cargo.toml`, `crates/openhuman-app/Cargo.toml`); status declarado: **early beta** (`README.md`).
- Escala: 7.740 arquivos versionados, com predominância Rust (4.358 `.rs`) e TypeScript/TSX (1.999 arquivos), além de 436 `.md` (resumo do repositório).
- Existe um arquivo `CITATION.cff` na raiz, indicando intenção de citação acadêmica ou formal (`CITATION.cff`); seu conteúdo [NÃO CONSTA NO RESUMO].

## 2. Propósito e público

- Propósito declarado: um "agent harness" para executar **mais de 500 agentes em um VPS de $10**, posicionado como aplicativo desktop "para pessoas" e biblioteca Rust "para desenvolvedores" (`README.md`).
- Público: usuários finais (app desktop macOS/Windows/Linux), desenvolvedores Rust (uso como biblioteca, com quickstart e guia de embedding) e operadores self-hosted (Docker/Compose) (`README.md`, `AGENTS.md`, `Dockerfile`, `docker-compose.yml`).
- Slogan de performance: tarefas de código em ~20 segundos, 2,6x menos tokens, ~8x menos memória/CPU que ferramentas típicas, arranque em um décimo de segundo (`README.md`).
- Benchmark público em repositório separado (`openhuman-benchmarks`), com execução replicável em SWE-bench (`README.md`).
- Documentação comunitária multi-idioma (árabe, chinês, japonês, coreano, alemão, turco, urdu) (`README.md`, `docs/`).

## 3. Arquitetura e stack

- **Frontend**: Vite + React 19, TypeScript, Redux Toolkit, Zustand, Tailwind CSS 4, Radix UI, Socket.IO client, Sentry React, Playwright/Vitest/WebDriverIO para testes (`app/package.json`).
- **Shell desktop**: Tauri v2 com runtime **Wry** (WKWebView/WebView2/WebKitGTK), explicitamente sem CEF/Chromium; plugins de single-instance, deep-link, updater, notificação, opener (`crates/openhuman-app/Cargo.toml`).
- **Núcleo Rust em processo**, com CLI e TUI como hosts alternativos (`AGENTS.md`).
- **Cadeia estrita de crates**, cada dependência apontando apenas para a camada imediatamente inferior:
  `openhuman-core -> openhuman-embed -> openhuman-tinyhumans -> openhuman-rpc -> {app, cli, tui}` — reforçada por `scripts/ci/check-crate-chain.mjs` (`AGENTS.md`).
- Domínios de negócio planos sob `crates/openhuman-core/src/<domain>/` (agent, memory, tools, security, channels, etc.), com contrato de controller, dispatch e auth sob `src/core/` (`AGENTS.md`).
- **Módulos `tiny*` vendorizados como submódulos git** sob `vendor/` (tinyagents, tinybus, tinymemory, tinymcp, tinysecurity, tinywallet, etc.), resolvidos via tabelas `[patch]` no `Cargo.toml` raiz para garantir identidade única de tipos (`Cargo.toml`).
- RPC: JSON-RPC 2.0 sobre o core, com envelopes, cliente HTTP, servidor com router e Socket.IO (`AGENTS.md`, `crates/openhuman-rpc/`).
- Fluxo de comunicação desktop: o core roda como task tokio gerenciada por `crates/openhuman-app/src/core_process.rs`; o frontend usa RPC HTTP em `127.0.0.1` com bearer por lançamento via comando `core_rpc_token` (`AGENTS.md`).
- Storage: backends na porta `tinystoragedrivers`, com features `storage-sqlite`, `storage-file`, `storage-mongodb` e URL via `OPENHUMAN_STORAGE_URL` / `[storage] url` (`AGENTS.md`).
- O `openhuman-app` é um "Cargo world" separado (excluído do workspace raiz) para não resolver GTK/WebKit/Tauri em comandos raiz (`Cargo.toml`).

## 4. Funcionalidades principais

- Execução de agentes com busca de ferramentas via **Jev**, um "modelo minúsculo" que escolhe a ferramenta correta entre 1.215, com top-pick de 86,8% vs 70,5% de busca por palavra-chave (`README.md`).
- **Compressão de tokens RLM** (Recursive Language Models, arXiv 2512.24601): resultados grandes de ferramentas são comprimidos; resultados muito grandes viram "handles" pesquisáveis pelo modelo (`README.md`).
- **Barramento Rust unificado** (inspirado no D-Bus do Linux): funcionalidades (busca, documentos, voz) plugam-se ao barramento e carregam sob demanda, com isolamento de falhas (`README.md`).
- **Memória integrada**: antes de cada turno, seleção do que importa dentro de um orçamento de tokens, com citações; motor de memória substituível por configuração (`README.md`).
- **Controle de navegador e desktop**: o agente usa navegador real e apps do desktop, com cliques escolhidos via Jev a partir dos botões em tela, sem screenshots; parada antes de qualquer pagamento (`README.md`).
- Voz/push-to-talk via plugin dedicado `tauri-plugin-ptt` (iOS; Android retorna `NotSupported`) (`packages/tauri-plugin-ptt/`, `app/src-tauri-mobile/Cargo.toml`).
- Channels, flows, skills, MCP, web3, media, documentos — todos como feature gates do core (`crates/openhuman-app/Cargo.toml`, `crates/openhuman-tui/Cargo.toml`).
- Frontend com chat (assistant-ui), gráficos (recharts), fluxos (xyflow), mascot Rive/Pixi/Three.js, walkthrough (react-joyride), i18n com verificação de cobertura (`app/package.json`, `scripts/i18n-*.ts`).
- Modo SaaS/AgentBox: variável `OPENHUMAN_AGENTBOX_MODE` no Docker e testes dedicados de isolamento de perfis SaaS (`Dockerfile`, `tests/saas_mode/`, `tests/saas_isolation/`).

## 5. Modelo de extensão, integrações e APIs expostas

- **Sistema de módulos plugáveis**: funcionalidades plugam-se a um barramento Rust; módulos nativos são baixados de um registry com **pins de versão e verificação de digest** no build do Docker (`README.md`, `Dockerfile`).
- **Admissão de módulos** via hash do executável host (tinybus `attach_linked`) — comentário de perfil em `Cargo.toml`.
- **Módulos linked em desenvolvimento**: crate `openhuman-modules-linked` é o único autorizado a depender de crates de módulos, atrás de feature `linked-modules` nunca presente em builds de produto; CI e builds publicados carregam releases com digest verificado (`crates/openhuman-modules-linked/Cargo.toml`).
- **API JSON-RPC 2.0** exposta pelo servidor do core (porta 7788 por padrão), incluindo namespaces como `openhuman.voice_*` (`Dockerfile`, `AGENTS.md`, `crates/openhuman-app/Cargo.toml`).
- **Biblioteca Rust embutível**: `openhuman-embed` oferece `Runtime`/`RuntimeBuilder` com presets de host e facades curadas (`config`, `artifacts`, `chat_surface`, `modules`, `identity`); lista `__host` doc-hidden restrita a tinyhumans e rpc (`AGENTS.md`).
- **CLI**: binário `openhuman-core` (via `openhuman-cli`), bins auxiliares `openhuman-fleet` e `test-mcp-stub`; pacote npm `openhuman` instala binários `openhuman` e `openhuman-tui` com script `postinstall` de download (`AGENTS.md`, `packages/npm/package.json`).
- **TUI**: cliente terminal standalone (ratatui/crossterm) que embute o core em processo (`crates/openhuman-tui/Cargo.toml`).
- **Integrações MCP**: testes de registry MCP multi-servidor e integração stdio (`tests/mcp_registry_e2e.rs`, `tests/mcp_stdio_integration.rs`).
- **Composio**: fixtures para GitHub, Gmail, Slack, Notion, Reddit, Instagram, Polymarket, etc. (`tests/fixtures/composio_*.json`).
- **Skills**: desenvolvimento em repositório externo separado (`tinyhumansai/skill-registry`); este repo consome bundles prontos de GitHub ou path local (`CONTRIBUTING.md`).
- **TinyHumans layer** (`openhuman-tinyhumans`): transporte de backend autenticado, providers hosted (integrations, voice, inference, channels, memory), login/token exchange, `/auth/me` (`AGENTS.md`).
- **MCP local do próprio repo**: `.claude/mcp.json` e 13 agentes de desenvolvimento sob `.claude/agents/` (architectobot, build-agent, qualityqueen, etc.), além de `AGENTS.md` como regras para coding agents (`.claude/`, `AGENTS.md`).

## 6. Estado, persistência e memória

- **Storage backend** no processo, sobre as ports `tinystoragedrivers`, com resolução por URL (`OPENHUMAN_STORAGE_URL` / `[storage] url`), slot de instalação e escopos de agente (`local` para o operador) (`AGENTS.md`).
- Features de storage: `storage-sqlite`, `storage-file`, `storage-mongodb` (no core), e no TUI também `storage-s3` e `storage-rabbitmq` como gates (`AGENTS.md`, `crates/openhuman-tui/Cargo.toml`).
- **Session store em disco** (`session_raw/`, `session_db/`, `tinyagents_store/`, estados de turno) atrás da feature `session-store`, instalado pelo app, CLI e TUI; caminhos legados ainda fazem fallback para arquivos de workspace quando nenhum store está instalado (`AGENTS.md`).
- **Memória de agente**: embutida, com seleção pré-turno sob orçamento de tokens e citações; motores substituíveis (`README.md`); especificação `docs/specs/memory-v2.md` indica evolução "memory v2" (`docs/specs/memory-v2.md`).
- **CortexDB**: testes e cenários de memória live (`tests/memory_cortexdb_live.rs`, `scripts/memory-scenarios/cortexdb/`); detalhes do motor [NÃO CONSTA NO RESUMO].
- **Keyring/segredos**: armazenamento de credenciais no nível do OS (Keychain, Credential Manager), com testes headless de keyring e secretstore (`SECURITY.md`, `tests/keyring_*`).
- Esquema de storage documentado e verificado por CI (`docs/storage-schema.md`, `scripts/ci/check-storage-schema.mjs`).
- Redux persist no frontend (`app/package.json`).

## 7. Segurança, isolamento e permissões

- **Política de segurança formal** (`SECURITY.md`): reporte por e-mail (não por issue pública), acknowledgement típico em 5 dias úteis, safe harbor, escopo focado em auth bypass, exfiltração, RCE e cadeia de dependências.
- **Container endurecido**: usuário não-root (UID/GID 10001), `read_only: true`, `no-new-privileges`, `cap_drop: ALL` com grant mínimo (CHOWN, SETUID, SETGID), tmpfs, limites de memória/CPU, healthcheck (`Dockerfile`, `docker-compose.yml`).
- **RPC autenticado**: bearer por lançamento entregue ao frontend via comando Tauri `core_rpc_token`; testes dedicados de segurança RPC (`json_rpc_auth_security_e2e.rs`, `tests/support/rpc_auth.rs`, `AGENTS.md`).
- **Redação (redaction) de dados**: corpora de caracterização de segurança, incluindo gaps conhecidos documentados (`tests/fixtures/security-redaction-*.json`).
- **Sandbox de skills**: ambiente com limites definidos, com revisão de comportamento e dependências ("onde possível") (`SECURITY.md`).
- **Dev connect restrito**: endpoint de depuração `GET /dev/connect` só em debug builds (ou com env), aceita apenas origem `app` de loopback e recusa navegações cross-site (`AGENTS.md`).
- **Verificações de CI de segurança**: `security-browser-egress.yml`, `security-native.yml`, checks de dependências de módulos de segurança e de storage bypass (`.github/workflows/`, `scripts/ci/`).
- **Tool de varredura OSS** próprio, com threat model e Dockerfile dedicados (`.oss-scanner/`).
- **Permissões Tauri**: diretórios `capabilities/` e `permissions/` no app desktop e no plugin PTT (`crates/openhuman-app/`, `packages/tauri-plugin-ptt/`).
- **Aprovação de ferramentas**: teste de registry de tools com approval (`tests/raw_coverage/tool_registry_approval_e2e.rs`); política detalhada [NÃO CONSTA NO RESUMO].
- **Parada antes de pagamentos** no controle de navegador/desktop (`README.md`).

## 8. Observabilidade, testes, CI e maturidade

- **Observabilidade**: Sentry em três processos distintos (frontend React, shell Tauri, core Rust) com DSNs separados; upload de símbolos/source maps e verificação em release; feature `crash-reporting` (`crates/openhuman-app/Cargo.toml`, `scripts/upload_sentry_symbols.sh`, `scripts/release/verify-sentry-sourcemaps.mjs`). Langfuse disponível como feature do TUI (`crates/openhuman-tui/Cargo.toml`). Testes de observability smoke (`tests/observability_smoke.rs`).
- **Testes — escala notável**:
  - ~217 arquivos de testes de integração Rust na raiz `tests/`, incluindo E2E JSON-RPC por domínio, caracterização de segurança, isolamento SaaS e fixtures de compatibilidade de sessão (`tests/`).
  - 98 arquivos de teste em `crates/openhuman-embed/tests/` e Playwright/WebdriverIO no frontend (`app/test/`).
  - ~86 testes unitários para os próprios scripts de CI (`scripts/__tests__/`).
- **Regras rígidas de testes**: testes Rust nunca inline (arquivos irmãos `<module>_tests.rs`); teste de comportamento de módulo pertence ao repo `vendor/tiny*` upstream, com um smoke test por módulo no host; cobertura de linhas alteradas mínima de **80%** (`AGENTS.md`).
- **CI em camadas**: "CI Lite" em PRs para main/release e "CI Full" para release; 25 workflows cobrindo build desktop, Android/iOS compile, App Store, E2E Playwright, security lanes, release staging/production, dependabot (`AGENTS.md`, `.github/workflows/`).
- **Meta-CI**: scripts que testam o próprio CI (ci-gate, test-ownership, storage-bypass, feature-forwarding, module-pins, crate-chain etc.), com baselines JSON versionados (`scripts/ci/`).
- **Hooks**: husky pre-push com verificação que exige `ripgrep` instalado (`CONTRIBUTING.md`).
- **Perfis de build cuidadosamente tunados**: release com thin LTO, 16 codegen units, strip, `line-tables-only`; profile `ci` separado para memória de rustc (`Cargo.toml`).
- **Maturidade**: early beta, com ainda "rough edges" (`README.md`); número de versão 0.64.20 sugere iteração intensa; auditorias de dependência datadas (2026-09/10) em `docs/dep-audit/`.

## 9. Limitações e lacunas observadas

- **Experimental/limitado em mobile**: o cliente iOS não faz parte do host desktop; PTT sem implementação Kotlin para Android (`AGENTS.md`, `app/src-tauri-mobile/Cargo.toml`).
- **Fallbacks legados**: "alguns caminhos legados ainda caem para workspace files quando nenhum store está instalado" (`AGENTS.md`).
- **Dívida de storage bypass**: existe baseline e motivo de isenção versionados (`scripts/ci/storage-bypass-baseline.json`, `storage-bypass-reasons`/`relocations`), indicando violações conhecidas e rastreadas, não eliminadas (`scripts/ci/`).
- **Divergência de licença**: raiz GPL-3.0-only vs pacote npm MIT (`Cargo.toml`, `packages/npm/package.json`).
- **WSL clássico (X11) não suportado** no desktop Windows; alerta de inicialização quando detectado (`CONTRIBUTING.md`).
- **Credenciais de skills revisadas "where possible"** — revisão de skills não garantida (`SECURITY.md`).
- **Ferramenta de comparação comercial** ("Hermes") usada em benchmark com números agregados, mas metodologia reside em repositório externo (`README.md`).
- **Áreas sem detalhe no resumo**: cálculo/custos do modo SaaS, procedimento de rotação de credenciais, detalhes do motor de memória padrão, plano de data retention de longo prazo — [NÃO CONSTA NO RESUMO].

## 10. Multiagente, celular/remoto e outras superfícies

- **Frota de agentes**: posicionamento central — 500+ agentes em um VPS de $10; bin `openhuman-fleet` para operação de frota; "fleet measurements" documentados (`README.md`, `AGENTS.md`).
- **Mobile (iOS)**: host Tauri próprio (`openhuman-mobile`, crate `staticlib/cdylib/rlib`, iOS-only com bloqueio de outros targets), com plugins de scanner de QR e push-to-talk; builds via Fastlane e workflows `ios-compile`/`ios-appstore`; upload para Google Play também scriptado (`app/src-tauri-mobile/Cargo.toml`, `fastlane/`, `scripts/release/upload-android-to-play.sh`).
- **Android**: suportado apenas com scanner de QR; PTT não implementado (`app/src-tauri-mobile/Cargo.toml`).
- **TUI remota/headless**: terminal client embutindo o core; CLI com modo `serve` headless em container (`crates/openhuman-tui/Cargo.toml`, `Dockerfile`).
- **Deploy cloud**: Docker/Compose self-hosted, templates para DigitalOcean (`.do/`) e Fly.io (`.fly/`), com(core em `0.0.0.0:7788`) (`docker-compose.yml`, `.do/app.yaml`, `.fly/fly.toml`).
- **Canais de mensagens**: testes de canais, session restart nativo e plataformas de notificação (`tests/native_channel_session_restart_e2e.rs`, `tests/raw_coverage/notification_platform_e2e.rs`); providers específicos [NÃO CONSTA NO RESUMO].
- **Webhooks e gatilhos**: filas de entrada duráveis e deduplicadas via `tinyeventqueues` (Composio triggers, agent webhooks) como feature gate (`crates/openhuman-app/Cargo.toml`).
- **Web3/cripto**: feature `web3` do core, crate `tinywallet`, testes `x402_twit_sh_live.rs` e script e2e de pagamento cripto (`crates/openhuman-app/Cargo.toml`, `vendor/tinywallet`, `tests/x402_twit_sh_live.rs`, `app/scripts/e2e-crypto-payment.sh`).
- **Acesso remoto de depuração**: fluxo "attach" que conecta um Chrome real ao core do desktop rodando com sessão autenticada (`AGENTS.md`).

## Funcionalidades marcantes

1. **Compressão de tokens RLM** — resultados de ferramentas comprimidos ou substituídos por handles pesquisáveis, sem descarte (`README.md`).
2. **Jev, buscador de ferramentas de 1.215 opções com 86,8% de acerto** — modelo minúsculo dedicado à seleção de ferramenta, melhor que busca por palavra-chave (`README.md`).
3. **Barramento Rust estilo D-Bus** com carregamento sob demanda e isolamento de falhas de módulos (`README.md`).
4. **Memória com orçamento de tokens e citações, pré-injeção a cada turno, motor substituível** (`README.md`).
5. **Controle de navegador sem screenshots** — Jev lê os botões reais da página e o agente para antes de pagamentos (`README.md`).
6. **Core compilado de 68 MB em um único processo** com arranque de ~0,1 s, reutilizável como biblioteca Rust para frotas inteiras (`README.md`).
7. **Governança de arquitetura mecanizada** — cadeia de crates, fronteiras de módulos, forwarding de features, ownership de testes e storage bypass todos verificados por scripts de CI com baselines versionados (`scripts/ci/`, `AGENTS.md`).
8. **Módulos nativos com pin de digest no build do container**, verificados novamente no carregamento (`Dockerfile`).
9. **13 agentes de codificação configurados no próprio repo** (`.claude/agents/`) — o projeto aparentemente se desenvolve com auxílio extensivo de agentes de IA (`.claude/agents/`); mecanismos exatos de uso [NÃO CONSTA NO RESUMO].
10. **Container com endurecimento defensivo completo** — read-only, caps mínimos, não-root, com comentários explicando cada capability concedida (`docker-compose.yml`).
