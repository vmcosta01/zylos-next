<!-- rascunho GhostCLI; modelo: gpt-6-astra; repo openclaw @ ac0aca0c8e338371447e4b5ffb1acd62ce420b10 2026-12-02 02:21:12 +0000; resumo 90910 chars; gerado em 2026-12-02T11:44:20.488Z; NAO conferido no codigo -->
## 1. Identificação

O repositório chama-se `openclaw`, com commit analisado `ac0aca0c8e338371447e4b5ffb1acd62ce420b10` datado de `2026-12-02 02:21:12 +0000` (`RESUMO DO REPOSITÓRIO`). A licença aplicada é MIT, sob titularidade da OpenClaw Foundation, datada de 2026 (`LICENSE`). O total de arquivos versionados é de 68.617 (`RESUMO DO REPOSITÓRIO`).

## 2. Propósito e público

Trata-se de um assistente de IA de código aberto que roda no próprio hardware do usuário e se conecta a diversos canais de comunicação (`README.md`). O público-alvo é composto por usuários finais, desenvolvedores e times que desejam executar um assistente pessoal ou compartilhado em modo multiplayer, sem depender de serviço hospedado (`README.md`). A governança é exercida pela OpenClaw Foundation, uma organização 501(c)(3) independente (`README.md`).

## 3. Arquitetura e stack

- A arquitetura é descrita como "gateway confiável, execução não confiável, política imposta por código" (`README.md`).
- O Gateway é o plano de controle local para sessões, ferramentas, eventos e conexões de canais (`README.md`).
- Há UI de controle web, CLI e TUI conectados ao Gateway (`README.md`).
- As linguagens principais são TypeScript (53.665 arquivos), seguidas de Markdown, Swift, TSX, JSON, Kotlin, Rust, Python e JavaScript (`RESUMO DO REPOSITÓRIO`).
- O repositório é organizado como um workspace `pnpm` (`README.md`, `CONTRIBUTING.md`).
- Há workspace Rust em `crates/Cargo.toml` com membros `openclaw-gateway-client` e `openclaw-node-host` (`crates/Cargo.toml`).
- A Control UI usa SolidJS 2.0.0-rc.18, Vite, Vitest, Zod, CodeMirror, Markdown-it e noVNC (`ui/package.json`).
- O cliente MCP `@modelcontextprotocol/client` 2.4.0 é utilizado (`ui/package.json`).
- O Gateway executa como processo Node.js (`docker-compose.yml`).
- Deploy containerizado via Docker, com imagens publicadas em registro de contêineres (`Dockerfile`, `.github/workflows/vercel-container-registry-publish.yml`, `.github/workflows/docker-release.yml`).
- Há apps nativos para macOS, iOS, Android, Linux e Windows em `apps/` (`README.md`, árvore).
- [NÃO CONSTA NO RESUMO] o framework de servidor HTTP específico usado pelo Gateway além de Node.js.

## 4. Funcionalidades principais

- Conexão com 20+ canais de mensagens, incluindo Discord, iMessage, Slack, Teams, Telegram, WhatsApp, Signal e Google Chat (`README.md`).
- Assistente pessoal (single-user) ou multiplayer, a depender da configuração (`README.md`).
- Controle via Control UI web, CLI e TUI (`README.md`).
- Apps companheiros para voz, Canvas, câmera, tela e ações locais em plataformas suportadas (`README.md`).
- Ferramentas, habilidades (skills) e plugins que estendem o assistente (`README.md`).
- Onboarding automatizado via `openclaw onboard --install-daemon` (`README.md`).
- Dashboard acessível por `openclaw dashboard` (`README.md`).
- Pareamento de remetentes desconhecidos em canais de DM via `openclaw pairing approve <channel> <code>` (`README.md`).
- Atualização diária automática ativada por padrão, com opt-out via `update.checkOnStart: false` (`README.md`).
- Integração com modelos hospedados e locais por meio de "model providers" plugáveis (`README.md`).

## 5. Modelo de extensão, integrações e APIs expostas

- Há um SDK de plugin documentado em `docs.openclaw.ai/plugins/building-plugins` (`README.md`).
- Plugins são publicados no ClawHub (`clawhub.ai`) (`README.md`).
- O repositório contém extensa infraestrutura de skills em `.agents/skills/`, com dezenas de skills específicas (`árvore`).
- Cada skill possui `SKILL.md` e workflows próprios (`AGENTS.md`).
- O Gateway expõe rotas autenticadas que podem ser consumidas por Prometheus (`docker-compose.yml`).
- Suporte a MCP (Model Context Protocol) via dependências no UI (`ui/package.json`).
- [NÃO CONSTA NO RESUMO] especificação formal da API REST/WebSocket do Gateway além do que é mencionado em `docker-compose.yml` (porta 18789) e pontas de bridge.
- Workflows para publicação de plugins em npm e clawhub (`.github/workflows/plugin-npm-release.yml`, `.github/workflows/plugin-clawhub-release.yml`).

## 6. Estado, persistência e memória

- Estado, memória e credenciais residem no hardware do usuário (`README.md`).
- SQLite é usado como armazenador de estado e cache em vez de novos formatos JSON/JSONL/sidecar (`AGENTS.md`).
- Arquivos persistentes incluem artefatos do usuário, imports/exports, anexos, logs, backups e contratos de ferramentas externas (`AGENTS.md`).
- Persistência via Kysely a partir de schemas SQL em `src/state`, com artefatos gerados em `.artifacts/kysely/` (`CONTRIBUTING.md`).
- Há referência a Postgres em `config/postgres-conformance-timings.json` e `.github/actions/postgres-conformance/` (`árvore`).
- Worktrees e perfis de worktree em `.openclaw/worktree-profiles/` (`árvore`).
- [NÃO CONSTA NO RESUMO] detalhes sobre esquema de tabelas e retenção.

## 7. Segurança, isolamento e permissões

- Mensagens de entrada tratadas como input não confiável (`README.md`).
- Pareamento obrigatório de remetentes desconhecidos em canais de DM (`README.md`).
- Ferramentas executam no host da sessão principal, salvo sandbox configurada (`README.md`).
- Há guias de segurança, exposure runbook e sandboxing (`README.md`).
- Decisão de autoridade por turno consolidada em `TurnGrant` congelado em `src/gateway/operator-admission.ts` (`AGENTS.md`).
- Recusas centralizadas em `src/gateway/operator-refusal.ts` (`AGENTS.md`).
- `AGENTS.md` estabelece que autoridade deve ser decidida uma única vez, sem releituras de role/owner/scope após o início (`AGENTS.md`).
- No container Docker, `cap_drop` remove `NET_RAW` e `NET_ADMIN`, e `security_opt: no-new-privileges:true` está aplicado (`docker-compose.yml`).
- Sandboxing opcional via Docker CLI, com montagem do socket `/var/run/docker.sock` comentada por padrão (`docker-compose.yml`).
- Revisão de segurança obrigatória com `.github/workflows/security-review.yml` e `.github/security-review-policy.yml` (`árvore`).
- Políticas CodeQL extensas com regras de fronteira (plugin trust boundary, process exec boundary, network SSRF boundary, etc.) (`.github/codeql/`).
- [NÃO CONSTA NO RESUMO] se há criptografia em repouso para o banco SQLite.

## 8. Observabilidade, testes, CI e maturidade

- CI extenso em `.github/workflows/` com mais de 130 workflows, incluindo `ci.yml`, `full-release-validation.yml`, `openclaw-release-checks.yml`, `install-smoke.yml`, etc. (`árvore`).
- Testes E2E para Discord, Slack, Telegram, iOS, Android, Web UI (`árvore`, `README.md`).
- Ferramentas de teste: Vitest, Playwright (Chromium e WebKit), e o fork Bun do OpenClaw (`ui/package.json`, `CONTRIBUTING.md`).
- CodeQL com múltiplas políticas críticas de qualidade e segurança (`.github/codeql/`).
- OpenTelemetry suportado no Gateway para traces, métricas e logs via OTLP HTTP (`docker-compose.yml`).
- Zizmor habilitado em `.github/zizmor.yml` (`árvore`).
- Baselines de desempenho em `config/` (ex.: `control-ui-startup-budget-baseline.json`, `postgres-conformance-timings.json`) (`árvore`).
- CHANGELOG granular por versão, com registros em `CHANGELOG/` (`CHANGELOG.md`).
- Maturity scorecard workflow: `.github/workflows/maturity-scorecard.yml` (`árvore`).
- [NÃO CONSTA NO RESUMO] badge de cobertura de testes unitários.

## 9. Limitações e lacunas observadas

- Instalação direta via `npm install` na raiz do repositório não é suportada; exige workspace pnpm (`README.md`).
- Node.js 22, 23 e 25 não são suportados para desenvolvimento a partir do fonte (`CONTRIBUTING.md`).
- Versões antigas do npm exigem omitir `--allow-scripts=openclaw` (`README.md`).
- Node.js abaixo de 24.22.1/26.12.1 é aceito mas com avisos sobre patches de segurança e possível truncamento de leituras TEXT do SQLite (`CONTRIBUTING.md`).
- PRs de apenas refatoração não são aceitos a menos que um maintainer solicite explicitamente (`CONTRIBUTING.md`).
- Limite rígido de 20 PRs abertos por autor; o label `r: too-many-prs` fecha automaticamente os excedentes (`CONTRIBUTING.md`).
- Telemetria de atualização diária ativa por padrão, derivando localização aproximada (`README.md`).
- Estatísticas anônimas de funcionalidades são opt-in; contagens de instalação sem identificador são enviadas sem opt-in apenas quando o receptor anuncia suporte (`README.md`).
- [NÃO CONSTA NO RESUMO] suporte a plataformas além das listadas (macOS, iOS, Android, Windows, Linux).

## 10. Multiagente, celular/remoto e outras superfícies

- O projeto é nativamente multiagente: há pasta `.agents/` com 322 arquivos e diretório `.agents/skills/` contendo skills como `claw-score`, `telegram-e2e-userbot`, `discord-clawd`, `slacrawl`, `gitcrawl`, `graincrawl`, `notcrawl`, `clawsweeper`, `autoreview`, `auto-qa`, `agent-transcript`, entre outras (`árvore`).
- Superfícies móveis: apps nativas em `apps/ios/` (iOS + WatchApp + ShareExtension + ActivityWidget), `apps/android/` (app + wear + wear-shared), com pipelines dedicados (`árvore`, `.github/workflows/ios-store-release.yml`, `.github/workflows/android-store-release.yml`).
- Superfície desktop: apps em `apps/macos/`, `apps/linux/` (com Tauri em `src-tauri`), e workflow de release Windows (`.github/workflows/windows-node-release.yml`, `.github/workflows/windows-gateway-release.yml`) (`árvore`).
- TUI/CLI: existe skill `prototype-openclaw-tui` e arquivos `cli-*.mjs`/`.mts` na raiz (`árvore`).
- Integração com Telegram userbot em `.agents/skills/telegram-e2e-userbot/` (`árvore`).
- Integrações com Slack, Discord, Telegram via skills E2E (`árvore`).
- Suporte a iroh-ffi (`.github/workflows/iroh-ffi.yml`) e live media runner (`.github/workflows/live-media-runner-image.yml`) (`árvore`).
- [NÃO CONSTA NO RESUMO] uso de LLMs específicos, apenas referência a Claude, Codex e modelos locais como plugins (`README.md`).

## Funcionalidades marcantes

- Execução 100% local com estado e credenciais no hardware do usuário, sem serviço hospedado (`README.md`).
- Gateway como plano de controle com política codificada e autoridade de turno congelada (`README.md`, `AGENTS.md`).
- Extensividade de canais (20+) com apps nativos em cinco plataformas (`README.md`).
- Catálogo massivo de skills em `.agents/skills/` voltadas para QA, release, manutenção de PRs e E2E (`árvore`).
- CodeQL com mais de 25 perfis de fronteira críticos de segurança e qualidade (`.github/codeql/`).
- Suporte nativo a MCP e plugin SDK com hub próprio (ClawHub) (`README.md`, `ui/package.json`).
- Pipelines de release multi-plataforma orquestrados (Android, iOS, macOS, Linux, Windows) (`árvore`).
- Modelo de contribuição rigoroso com PR template orientado a impacto, problema resolvido e evidência (`CONTRIBUTING.md`).
- Governança por fundação independente com doadores (OpenAI, Amazon, NVIDIA, Red Hat, etc.) sem controle acionário (`README.md`).
