# OpenBot (CopilotKit): relatório factual de engenharia reversa (lente de repositório)

> Alvo: `github.com/CopilotKit/OpenBot` (pedido como "CopilotKit/OpenBot"; `git remote -v` confirma `https://github.com/CopilotKit/OpenBot.git`, manifest raiz `package.json` com `"name": "openbot"`; sem redirecionamento nem nome divergente) @ `3417abe63fe47cd8c617cae59717785ea24f82a4` (commit de 2026-12-01 18:25:09 -0800, "Keep the install token out of every address Desktop and the Recorder open (#2667)").
> Clone lido: `C:/Users/<usuario>/espectro-repos/OpenBot` (clone raso, somente leitura; nenhum código, build, teste ou script do alvo foi executado).
> Os caminhos abaixo são relativos à raiz do clone. "(só doc)" quer dizer que a afirmação vem de README/CHANGELOG/doc/comentário e não foi conferida no código que a implementa. `[NÃO-VERIFICADO]` quer dizer que não foi conferida.
> Escopo: só descrição. Não há comparação com nenhum outro sistema.
> Ressalva estrutural: o **código-fonte do servidor (backend) não está neste repositório**. O `docker-compose.yml` puxa o servidor como imagem publicada (`ghcr.io/copilotkit/openbot`, "PULLED, NEVER BUILT HERE"), e caminhos citados em comentários, como `server/src/config.ts` e `agent-computer/src/shell.ts`, não existem no clone (`git ls-files | grep -c '^server/'` = 0, medido). Toda afirmação sobre comportamento do servidor é, portanto, no máximo "(só doc)".

## 1. Identificação

| item | valor | fonte |
|---|---|---|
| Nome | OpenBot, "A modular, self-hostable workspace for AI coworkers" | `README.md`, `package.json` |
| Versão | 1.2.7 (raiz e app desktop); `extension` 0.0.0; `mobile` 0.0.1; `management-agent` 0.1.0 | `package.json`, `desktop/src-tauri/Cargo.toml`, `extension/package.json`, `mobile/package.json`, `management-agent/package.json` |
| Licença | MIT, "Copyright (c) 2026 CopilotKit" (template da aplicação). "CopilotKit Intelligence" tem licença separada, gratuita para uso local/avaliação e paga em produção (só doc) | `LICENSE`, `package.json`, `README.md` ("Open source, local operation, and licensing") |
| Gerenciador / runtime | Bun 1.4.3 com workspaces `app`, `shared`, `extension`, `management-agent`, `tokens` | `package.json` |
| Linguagens (arquivos, medido) | 6674 arquivos versionados: 4252 `.ts`, 1542 `.tsx`, 159 `.py`, 142 `.rs`, 151 `.json`, 62 `.md`; Go só no helper do 1Password | `git ls-files` (medido), `desktop/onepassword-helper/go.mod` |
| Por diretório (medido) | app 4398, mobile 681, desktop 541, extension 219, shared 190, scripts 103, api 70, tests 55; 15 diretórios `agent-*` | `git ls-files` (medido) |
| Código gerado (medido) | 2787 arquivos sob `*/generated/*` (clientes Orval a partir do OpenAPI); em `app/src/lib/api` só 2 arquivos não são gerados | `git ls-files \| grep -c /generated/` (medido), `package.json` (`api:generate`) |
| LOC sem gerados (medido, aprox.) | app ≈510,8 mil; desktop/src-tauri (Rust) ≈181,7 mil; desktop/src (frontend) ≈50,8 mil; extension ≈65,4 mil; agent-* ≈43,5 mil; shared ≈31,3 mil; management-agent ≈9,1 mil; mobile ≈7,2 mil; api (testes TS) ≈4,5 mil | `git ls-files <dir> \| grep -v /generated/ \| ... \| xargs cat \| wc -l` (medido; inclui testes) |
| Histórico | clone raso (1 commit); cadência não medível pelo git. `CHANGELOG.md` tem ≈954 KB | `git log`, `ls -la` |

## 2. Propósito e público

- Espaço de trabalho para "AI coworkers" (Bots) com escolha de modelos (OpenAI, Claude, Gemini, ou modelos abertos via endpoint compatível com OpenAI), agentes próprios conectados via AG-UI e infraestrutura própria (só doc: `README.md`, "Your workspace. Your stack.").
- Público individual: app desktop "fully self-contained" que junta frontend e backend Docker no laptop (só doc: `README.md`, "On your laptop"); a parte desktop está no repositório (`desktop/`).
- Público corporativo: "OpenBot for Business" com login corporativo, permissões de ferramentas, aprovações e auditoria, em Kubernetes via Helm charts `openbot-bundle`/`openbot` (só doc: `README.md`, "For your team", "Architecture"). Os charts Helm não estão versionados neste clone (`git ls-files | grep -iE 'chart|helm'` só retorna componentes de gráfico de UI e testes, medido).
- Contribuidores: `AGENTS.md`/`CLAUDE.md` exigem ler `docs/api-and-migrations.md` antes de mexer em API/banco ("anything a released app uses keeps working for 12 months, and a migration never breaks a running server") e `docs/design-system.md` antes de mexer em tokens/primitivos. `prompt.txt` (≈30 KB) é um roteiro para um agente de código instalar o OpenBot ("You are helping somebody set up OpenBot").

## 3. Arquitetura e stack

Três partes declaradas: frontends, backend e CopilotKit Intelligence (só doc: `README.md`, "Architecture"). O que está e o que não está no repositório:

- **Frontend web** (`app/`): React 19, Vite 7, Tailwind 4, TanStack Router/Query/Form/Table, shadcn, `@copilotkit/react-core` 1.88.0, `@ag-ui/core` 1.0.2, `better-auth` + `@better-auth/sso`, xterm, mermaid, katex, dompurify (`app/package.json`). `app/src/lib` tem módulos por domínio (copilot, artifacts, plugins, channels, agents, computers, voice, routines, organizations, audit, learning, recorder etc.) (`git ls-files app/src/lib`, medido). `app/serve.ts` serve o build.
- **Desktop** (`desktop/`): Tauri 2, crate `openbot-desktop` (edição 2021, `rust-version = "1.90"`), frontend React em `desktop/src`, ~110 arquivos Rust em `desktop/src-tauri/src` (instalação/atualização de engine Docker/Podman, relay para OpenBot remoto, 1Password, telemetria, security floor, login ChatGPT/Claude) (`desktop/src-tauri/Cargo.toml`, `git ls-files desktop/src-tauri/src`).
- **Mobile** (`mobile/`): Expo ~55, React Native 0.83.10, `expo-router` (`mobile/package.json`).
- **Extensão de navegador "Recorder"** (`extension/`, `@openbot/recorder-extension`): AG-UI client/core/proto 1.0.2, `@copilotkit/learning`, `phoenix` 1.8.15 (`extension/package.json`, `extension/src/offscreen/phoenix-session.ts`).
- **Backend**: NÃO está no repo. `docker-compose.yml` define `server`, `worker`, `migrate`, `agent-bot`, `agent-langgraph`, `agent-computer` todos com a mesma imagem `ghcr.io/copilotkit/openbot:${OPENBOT_BACKEND_TAG}`, entrypoint `/app/bin/openbot server`, e `supervisor` com `ghcr.io/copilotkit/openbot-supervisor`. A tag vem de `backend-images.env` (não lido: bloqueado pela denylist de `*.env` deste ambiente).
- **Dados**: `postgres` com `pgvector/pgvector:pg17`; `object-storage` e `object-storage-init` de `ghcr.io/copilotkit/intelligence/local-object-storage*` fixados por digest sha256; o init roda `mc version enable local/openbot-artifacts` (`docker-compose.yml`). O rascunho chamava isso de "MinIO": o código usa o cliente `mc` e uma imagem própria da CopilotKit; "MinIO" não foi conferido `[NÃO-VERIFICADO]`.
- **Agentes externos de referência** (15 diretórios `agent-*`, medido): `agent-adk`, `agent-ag2`, `agent-agno`, `agent-antigravity`, `agent-claude-sdk`, `agent-crewai`, `agent-langgraph-agui`, `agent-langgraph-ts`, `agent-langroid`, `agent-llamaindex`, `agent-mastra`, `agent-microsoft`, `agent-openai-agents`, `agent-pydantic-ai`, `agent-strands`. Os Python são apps FastAPI que montam o adaptador AG-UI do framework (ex.: `agent-ag2/src/main.py` monta `AGUIStream(agent).build_asgi()`; `agent-claude-sdk/src/main.py` usa `ag_ui_claude_sdk.add_claude_fastapi_endpoint`). No compose, os "harness" recebem `OPENBOT_TOOL_URL=http://host.docker.internal:3001/api/agent-tools/call` (`docker-compose.yml`).
- **management-agent** (`management-agent/`): agente Bun/TS para Kubernetes (`kube.ts`, `flux.ts`, `enroll.ts`, `jobs.ts`, `backup-target.ts`) que manda heartbeat ao serviço de gestão da CopilotKit (`management-agent/src/agent.ts`, comentário de cabeçalho; `config.ts` `heartbeatIntervalMs`).
- **Contrato de API** (`api/`): OpenAPI dividido em 32 arquivos `api/openapi/*.yaml`, empacotado com Redocly em `api/openapi.yaml` (443 paths, 553 `operationId`, medido por grep) e AsyncAPI 3.1.0 em `api/asyncapi.yaml` (11 canais, 20 operações, medido) (`package.json` `api:bundle`, `api/asyncapi.yaml`).
- **Design tokens** (`tokens/`): gerador `tokens/generate.ts` (`package.json` `tokens:generate`).

## 4. Funcionalidades principais

- **Bots com computador próprio**: serviço `agent-computer` com a mesma imagem do servidor; o servidor "suspende computadores ociosos" como trabalho agendado (só doc: comentários em `docker-compose.yml`). Provedores externos Daytona/E2B/Modal aparecem só no texto alternativo da figura de arquitetura (só doc: `README.md`), não no compose.
- **Visualização/controle remoto do computador do Bot e terminal**: canais AsyncAPI `botScreen`, `botTerminal`, `windowsComputerScreen`, `windowsComputerLink` com operações de envio de tela e recebimento de entrada (`api/asyncapi.yaml`); `@xterm/xterm` no app (`app/package.json`).
- **Artefatos versionados**: rotas `artifacts`, `artifact-comments`, `artifact-exports`, `artifact-pages`, `artifact-sharing` (`api/openapi/`), canal `artifactEvents` (`api/asyncapi.yaml`), bucket versionado (`docker-compose.yml`). Que cada salvamento gera nova versão no bucket é do comentário do compose (só doc).
- **Aprovações e auditoria**: `api/openapi/approvals.yaml`, `api/openapi/audit-events.yaml`, `shared/approval-outcomes.ts`, `docs/approvals.md`. Aplicação das políticas ocorre no servidor (só doc).
- **Rotinas agendadas, memória e "Automatic Learning"**: `api/openapi/schedules.yaml`, `memory.yaml`, `learning.yaml`; `app/src/lib/routines`, `app/src/lib/learning`; `docs/routines.md`, `docs/automatic-learning.md` (só doc quanto ao comportamento).
- **Plugins/conectores**: Composio, Arcade, Google Drive, Notion e "MCP by URL" (só doc: `docs/plugins/*.md`); `desktop/src-tauri/src/composio.rs`, `scripts/setup-composio.ts`, `scripts/mock-knowledge-mcp.ts`.
- **Recorder**: extensão Chrome (mínimo Chrome 125) que acompanha abas via CDP (`debugger`) e grava passos com mascaramento de valores sensíveis (`extension/src/manifest.ts`, `extension/src/background/network/debugger.ts`, `extension/src/background/content-masking.ts`).
- **Atualização do desktop**: `tauri-plugin-updater` verificando assinatura minisign contra chave pública (o comentário do `Cargo.toml` diz `tauri.conf.json`, mas no clone o `pubkey` aparece em `desktop/src-tauri/tauri.macos-signing.conf.json` e `tauri.windows-signing.conf.json`, medido por grep) (`desktop/src-tauri/src/app_update.rs`, `shell_updates.rs`).
- **Login com assinatura ChatGPT/Claude** para os harnesses: `desktop/src-tauri/src/chatgpt_sign_in.rs`, `claude_sign_in.rs`; serviços `agent-claude-plan` e `agent-chatgpt-plan` no compose; `agent-claude-sdk/src/main.py` documenta que `CLAUDE_CODE_OAUTH_TOKEN` de plano Pro/Max é aceito e que `ANTHROPIC_API_KEY` tem precedência.

## 5. Modelo de extensão, integrações e APIs expostas

- **AG-UI** é o contrato de agentes: cada `agent-*` expõe um endpoint AG-UI com o adaptador do próprio framework (`agent-ag2/src/main.py`, `agent-claude-sdk/src/main.py`); `docs/agent-frameworks.md`. A lista de frameworks "first-class" do README (LangChain, Mastra, Pydantic AI, Agno, CrewAI, Claude Agent SDK, Microsoft, ADK, Strands, Oracle Agent Spec) é sobre o ecossistema AG-UI (só doc: `README.md`, "Built on CopilotKit and AG-UI").
- **Ferramentas do OpenBot para agentes externos**: chamada HTTP a `/api/agent-tools/call` via `OPENBOT_TOOL_URL` (`docker-compose.yml`). A implementação está no servidor (não no repo).
- **MCP**: "MCP connects tools" (só doc: `README.md`); `docs/plugins/mcp-by-url.md`; servidor MCP de mentira para teste em `scripts/mock-knowledge-mcp.ts`.
- **API REST** versionada (`/api/v2/...`, ver `CHANGELOG.md`) descrita em `api/openapi.yaml`; política de depreciação com cabeçalhos `Deprecation`/`Sunset` e ≥12 meses (só doc: `CHANGELOG.md` "Unreleased", `docs/api-versioning.md`). 24 testes `api/openapi-*.test.ts` (medido) validam propriedades do contrato (ex.: `openapi-rate-limit.test.ts` exige que toda operação autenticada documente 429; `openapi-address-length.test.ts`); `api/asyncapi-diff.ts` + `accepted-live-breaking-changes.md` controlam quebras no AsyncAPI.
- **Tempo real**: AsyncAPI com canais `conversationEvents`, `artifactEvents`, `botScreen`, `windowsComputerScreen`, `windowsComputerLink`, `botTerminal`, `threadStream`, `trajectoryCapture`, `organizationThreadStream`, `organizationTrajectoryCapture`, `voiceCall` (`api/asyncapi.yaml`). Webhooks: não encontrados como tal no contrato `[NÃO-VERIFICADO]`.
- **Cofres**: 1Password via helper Go com `github.com/1password/onepassword-sdk-go v0.4.1` (`desktop/onepassword-helper/go.mod`) e módulo `desktop/src-tauri/src/onepassword/` (preenchimento de login, checagem de domínio eTLD+1 em `site.rs`). HashiCorp Vault e AWS Secrets Manager: só doc (`README.md`, alt-text da arquitetura).
- **Slack / Microsoft Teams**: no README são links de "early access" (só doc: `README.md` "Web, mobile, and chat"; tabela de rotas `/bots/:id/reach` "Team edition"). No repo há só modelos gerados (`app/src/lib/api/generated/model/slackTriggerConfig.ts`, `slackLinkCode.ts`); a integração em si está no servidor.
- **Clientes gerados**: Orval gera clientes para app, mobile e extensão a partir do mesmo OpenAPI (`package.json` `api:generate`; `app/orval.config.ts`, `mobile/orval.config.ts`, `extension/orval.config.ts`).

## 6. Estado, persistência e memória

- **PostgreSQL 17 + pgvector** (`docker-compose.yml`). O comentário descreve o conteúdo ("the audit trail, the policy store and the agent tables") e que o servidor aplica as próprias migrações ao iniciar (só doc: `docker-compose.yml`, linhas iniciais e serviço `postgres`). Serviços `worker`/`migrate` permanecem no compose mas "nothing in this release starts" eles (`x-openbot-scheduled-work: server`).
- **Objetos/artefatos**: bucket `openbot-artifacts` versionado; volume `artifacts-data` "Every artifact and every version of it" (`docker-compose.yml`). Que o conteúdo de artefatos nunca vai ao Postgres: `[NÃO-VERIFICADO]` (afirmado no rascunho; não encontrado no compose nem no código presente).
- **Volumes de agente**: `agent-workspace`, `agent-profiles` (`docker-compose.yml`).
- **Memória/aprendizado/conversas duráveis**: atribuídos ao CopilotKit Intelligence, separado e licenciado à parte (só doc: `README.md`). Contrato em `api/openapi/memory.yaml`, `learning.yaml`, `api/intelligence-reserved.yaml`.
- **Desktop**: login em OpenBot remoto guardado no cofre do SO via crate `keyring` 4.2 (Keychain / Credential Manager / Secret Service) (`desktop/src-tauri/Cargo.toml`, `desktop/src-tauri/src/connected/credentials.rs`); floor de segurança com maior serial verificado persistido no diretório de config (`desktop/src-tauri/src/security_floor.rs`, doc-comment); identidade de telemetria (UUID aleatório) e fila em `usage-data.json`/dados locais (só doc: `desktop/TELEMETRY.md`).
- **Extensão**: `unlimitedStorage` e IndexedDB; `fake-indexeddb` só em testes (`extension/src/manifest.ts`, `extension/tests/database.test.ts`).

## 7. Segurança, isolamento e supply-chain

- **Separação de rede no compose**: redes `data` (Postgres e quem o acessa por nome) e `default` (Bots); `server` fica nas duas (`docker-compose.yml`, bloco `networks:`). Nuances que o rascunho omitia: (a) a rede `data` não é `internal: true` (grep `internal:` só casa `host.docker.internal`, medido); (b) o próprio comentário registra que, mesmo sem o nome DNS, o Postgres era alcançável pelo gateway padrão a partir de `agent-computer` ("answered and began authenticating as `openbot`... with the password in this file"), e a mitigação adotada foi publicar portas só em loopback (127.0.0.1 e ::1). A credencial do Postgres está no próprio compose (caminho citado, valor não reproduzido). O comentário também cita `agent-computer/src/shell.ts`: "isolation is the container's job" (arquivo não presente no repo).
- **Autenticação dos agentes externos**: middleware FastAPI exige cabeçalho `x-openbot-agent-token` igual a `MANAGED_AGENT_TOKEN` com `hmac.compare_digest`, exceto `/health`; token ausente no ambiente recusa tudo (`agent-ag2/src/main.py`). Padrão presente nos 13 `agent-*/src/main.py` Python (`grep -rl compare_digest`, medido; `agent-langgraph-ts` e `agent-mastra` são TS e não foram conferidos) ; `agent-claude-sdk/tests/test_auth_middleware.py` testa.
- **Security floor** no desktop: documento assinado Ed25519 (`ed25519-dalek` 3, verificação estrita RFC 8032, só verifica), maior serial guardado contra replay; abaixo do piso o backend local é parado (`desktop/src-tauri/src/security_floor.rs`, `desktop/src-tauri/Cargo.toml`); mesma regra em `shared/security-floor.ts` para mobile, Recorder e Cloud (doc-comment). Workflow `.github/workflows/security-floor.yml`.
- **Segredos em memória**: senha do 1Password em `Secret(zeroize::Zeroizing<String>)` (`desktop/src-tauri/src/onepassword/mod.rs`).
- **Redação de logs**: `logging.rs` define regras regex e `redact`/`redact_keeping_ids` (inclui padrão genérico `[A-Za-z0-9_\-+=]{20,}`) (`desktop/src-tauri/src/logging.rs`). O ajuste do `cli.log` (email trocado por IDs da conta) está no CLI empacotado, não neste repo (só doc: `CHANGELOG.md` "Unreleased"; `desktop/TELEMETRY.md` cita o pin `copilotkit@c18d337` em `desktop/intelligence-cli.json`).
- **OAuth**: escopo `openbot` restrito a `openbot-desktop-oauth`, `openbot-mobile`, `openbot-cli` (só doc: `CHANGELOG.md`, "Unreleased"). Login SSO no app via `better-auth`/`@better-auth/sso` (`app/package.json`); provedores Google/Microsoft/Okta/Apple (só doc: `README.md` "Sign in").
- **Extensão Recorder com permissões amplas**: `debugger`, `scripting`, `webNavigation`, `nativeMessaging`, `offscreen`, `host_permissions: ["<all_urls>"]` e `externally_connectable` para `<all_urls>` (`extension/src/manifest.ts`). Mascaramento de campos sensíveis por digest no service worker (`extension/src/background/content-masking.ts`). Chave pública em `extension/keys/public-key.txt`.
- **Telemetria ligada por padrão no desktop** (checkbox marcado no setup; opt-out por Settings, `COPILOTKIT_TELEMETRY_DISABLED` ou `DO_NOT_TRACK`); vinculação pseudônima ao usuário PostHog via fingerprint SHA-256 (só doc: `desktop/TELEMETRY.md`; o nome `DO_NOT_TRACK` aparece em `desktop/src-tauri/src/desktop_telemetry.rs`). `docs/TELEMETRY.md` e `docs/telemetry-queries.sql` existem.
- **Gestão remota em Kubernetes ligada por padrão** com licença de equipe: heartbeat por mTLS a cada minuto com versão, digests, última migração, contagens de prontidão; pode reiniciar workloads e gerar support bundle sob comandos assinados pela CopilotKit; desligável por `management.enabled=false` (só doc: `README.md` "CopilotKit management, on by default"; implementação parcial em `management-agent/src/agent.ts`, `management-agent/tests/chart-signature.test.ts`).
- **Supply-chain**: imagens de object storage fixadas por digest; servidor por tag `sha-` em `backend-images.env` (só doc: comentário do compose); `docs/cosign.pub`; `.github/published-images.json`; `.github/workflows/security_zizmor.yml` + `.github/zizmor.yml` (lint de workflows); `renovate.json`; `overrides` de `fast-xml-parser`/`lodash-es` (`package.json`); verificação de digest de instaladores no desktop (`desktop/src-tauri/src/install.rs`, comentário no Cargo.toml).

## 8. Observabilidade, testes, CI e maturidade

- **Testes (medido)**: 1251 arquivos `*.test.ts(x)` no repo, dos quais 883 em `app/` (colocalizados e em `app/tests/`); 106 `test_*.py`; 115 arquivos `.rs` com `#[test]`/`#[tokio::test]`. `bun test` é o runner (`package.json`). Smoke em `tests/smoke` com `OPENBOT_SMOKE=1`. Nada foi executado aqui.
- **CI**: 22 workflows em `.github/workflows/` (ci, contributor-ci, ci-watch, desktop/desktop-build/desktop-signing/desktop-macos-signing/desktop-shell-updates/desktop-upgrade, mobile-build, images, internal-build, release/publish-release/release-note-edited, downloads-sync, merge-queue-sweep, model-compat, model-lock, security-floor, security_zizmor, upstream-upgrade) mais `.github/ci-budgets.json` e ações `test-shard`, `stop-on-failure` (`git ls-files .github`, medido).
- **Lint/format**: Biome com `--error-on-warnings` (`package.json`, `biome.json`); Redocly lint do OpenAPI (`redocly.yaml`, `package.json` `api:lint`).
- **Logs do desktop**: `tauri-plugin-log` com rotação por tamanho, timestamps UTC, redação antes de gravar (`desktop/src-tauri/Cargo.toml`, `desktop/src-tauri/src/logging.rs`, `logging_file_tests.rs`).
- **Política de compatibilidade** de 12 meses e migrações não-quebrantes (`AGENTS.md`; `release-policy.json`; `docs/api-and-migrations.md` (só doc)).
- **Skills para agentes de código**: `.claude/skills/openbot-copy`, `openbot-data-access`, `openbot-screen-layout` (`git ls-files .claude`).
- Maturidade: versão 1.2.x publicada, instaladores assinados/notarizados para Mac e Windows (só doc: `README.md`); `docs/windows-signing.md`, `Tauri-signing-SKILL.md`.

## 9. Limitações e lacunas observadas

- **Backend fechado a este repo**: servidor, supervisor, `agent-computer`, CopilotKit Intelligence e charts Helm chegam como imagens/artefatos externos; o que o repo contém é o contrato (OpenAPI/AsyncAPI), os clientes e o empacotamento. Afirmações sobre aplicação de políticas, aprovação, auditoria, rate limit e isolamento de computador só podem ser (só doc) a partir deste clone.
- **Dependência de licença**: Intelligence exige licença (gratuita local/trial, paga em produção) e internet para download inicial, login e renovação da licença local (só doc: `README.md`).
- **Rate limit**: o contrato exige 429 `RATE_LIMITED` com `Retry-After` por pessoa, chave de API e organização (`api/openapi-rate-limit.test.ts`, doc-comment); valores numéricos dos limites não constam no repo `[NÃO-VERIFICADO]`.
- **Isolamento de rede depende de publicação em loopback**: ver seção 7; o compose documenta o caminho pelo gateway que motivou a regra.
- **macOS/WKWebView**: a API de Notification da página é negada pelo web view, por isso `tauri-plugin-notification` a substitui (comentário em `desktop/src-tauri/Cargo.toml`).
- **`localhost` ambíguo**: portas publicadas em 127.0.0.1 e ::1 porque "`localhost` is not one address" (`docker-compose.yml`, serviço `postgres`).
- **Regressão de login 1.2.5–1.2.6**: `returnTo` excedia 2048 caracteres ao pedir todas as permissões; corrigido em 1.2.7 guardando o endereço no servidor por até 1 h (só doc: `CHANGELOG.md`, seção "1.2.7", "Signing in").
- `backend-images.env` não foi lido (denylist de `*.env` do ambiente de análise); a tag exata do backend fica `[NÃO-VERIFICADO]`.

## 10. Lentes executadas e skips

- **Lente executada**: só a de repositório (leitura estática com Read/Grep/`git ls-files`/`git log -1`/`wc`/`sed`/`head`/`awk`). Nenhum código, build, teste ou script do alvo foi executado. Lentes REA (binário/runtime: instaladores, imagens `ghcr.io/copilotkit/*`) e mimic (tráfego: heartbeat de gestão, telemetria, AG-UI) não executadas: fora do escopo do pedido e exigiriam rodar ou baixar o alvo. Elas seriam as únicas capazes de verificar o backend, que não está no repo.
- **Delegação**: leitura feita diretamente pelo coordenador, sem subagentes, conforme o pedido.
- **Ponto de partida**: rascunho GhostCLI `docs/reverse-engineering/rascunhos-ghost/OpenBot.md` (zylos-next), não conferido. Das ≈42 afirmações dele, **15 foram corrigidas ou removidas**; a lacuna `[NÃO CONSTA NO RESUMO]` (rate limit) foi preenchida parcialmente pelo contrato. Exemplos:
  1. Teste `openapi-conversations.test.ts`: não existe; o arquivo real é `api/openapi-create-conversation.test.ts`.
  2. "Apenas em `app/tests/` há mais de 1000 arquivos de teste": falso; são 883 arquivos de teste em todo `app/` e 1251 no repo (medido).
  3. "Mais de 90 permissões na URL ... quebrando o login até a versão 1.2.7": "90" não consta; o `CHANGELOG.md` diz que quebrou desde 1.2.5 e foi **corrigido** em 1.2.7.
  4. "Isolamento de rede rigoroso ... impede que um bot alcance o banco": a rede `data` não é `internal`, e o próprio compose registra o acesso pelo gateway; a proteção real é a publicação em loopback.
  5. "Daytona, E2B ou Modal (`docker-compose.yml`)": não estão no compose; só no texto alternativo da figura do README.
  6. "Integrações diretas com Slack e Teams": no repo são links de early access e modelos gerados; a integração está no servidor externo.
  7. "Socket `artifactEvents` (`CHANGELOG.md`)" e título "Webhooks": o canal está em `api/asyncapi.yaml`; webhooks não foram encontrados.
  8. "Backend ... (`README.md`, `docker-compose.yml`)" apresentado como parte do repo: o código do servidor não está no clone (ressalva acrescentada no cabeçalho).
  9. "MinIO": o compose usa imagem própria `ghcr.io/copilotkit/intelligence/local-object-storage` e o cliente `mc`; "MinIO" virou `[NÃO-VERIFICADO]`.
  10. "Artefatos nunca vão para o PostgreSQL": não encontrado; marcado `[NÃO-VERIFICADO]`.
  11. Correção do `cli.log` atribuída ao "log do backend no Desktop": é o CLI empacotado (pin em `desktop/intelligence-cli.json`), fora deste repo.
  12. "Licenciamento restritivo" do Intelligence: o README diz que local e avaliação são gratuitos; trocado por descrição factual.
  13. Atualizações "verificadas contra chaves minisign" só para macOS: o `Cargo.toml` só traz o comentário; o `pubkey` está em `desktop/src-tauri/tauri.macos-signing.conf.json` e também em `tauri.windows-signing.conf.json`, logo não é exclusivo do macOS.
  14. Citações a fontes inexistentes ("resumo do repositório") substituídas por arquivos reais.
  15. A seção 10 do rascunho ("Multiagente, celular/remoto") não segue o formato; o conteúdo foi redistribuído nas seções 3–5.
- Acrescentado o que o rascunho não tinha: ausência do backend no repo, management-agent com gestão remota ligada por padrão, telemetria ligada por padrão, permissões amplas da extensão, contagens de OpenAPI/AsyncAPI, 15 agentes AG-UI com token por `hmac.compare_digest`, login por assinatura ChatGPT/Claude, `prompt.txt`, skills em `.claude/skills/`.

## Funcionalidades marcantes

- **Um mesmo contrato AG-UI para 15 frameworks de agente**, cada um como app FastAPI/TS mínimo; nos 13 Python o token de servidor é comparado em tempo constante (`agent-ag2/src/main.py`, `agent-claude-sdk/src/main.py`, demais `agent-*/src/main.py`).
- **Security floor assinado Ed25519 com anti-replay por serial**, que para o backend local abaixo do piso e vale também para mobile, Recorder e Cloud (`desktop/src-tauri/src/security_floor.rs`, `shared/security-floor.ts`).
- **Contrato de API como fonte única**: OpenAPI de 553 operações + AsyncAPI de 11 canais, com testes de propriedade do contrato (429 em toda rota autenticada, tamanho de endereço) e diff de quebras, gerando clientes para web, mobile e extensão (`api/openapi.yaml`, `api/asyncapi.yaml`, `api/openapi-rate-limit.test.ts`, `api/asyncapi-diff.ts`, `package.json`).
- **Recorder de navegador via CDP com mascaramento de segredos por digest entre abas e frames** (`extension/src/manifest.ts`, `extension/src/background/network/debugger.ts`, `extension/src/background/content-masking.ts`).
- **Desktop que instala e opera o backend Docker/Podman sozinho**, incluindo pré-download de imagens OCI com retomada e verificação, e relay HTTP/1 em loopback para OpenBot remoto (`desktop/src-tauri/src/early_images.rs`, `early_downloads.rs`, `engine.rs`, `connected/relay.rs`).
- **Integração 1Password nativa** com helper Go, checagem de domínio eTLD+1 e segredo zerado na liberação (`desktop/onepassword-helper/go.mod`, `desktop/src-tauri/src/onepassword/site.rs`, `onepassword/mod.rs`).
- **Compose comentado como registro de decisões de segurança**, incluindo a prova do vazamento pelo gateway que levou à publicação só em loopback (`docker-compose.yml`, serviço `postgres` e bloco `networks:`).
