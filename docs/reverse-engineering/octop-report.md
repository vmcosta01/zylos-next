# Relatório de engenharia reversa por leitura: TencentCloud/Octop

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/TencentCloud/Octop (inferido do cabeçalho e `README.md:17` badge) |
| Commit | `3935f8438b3d9c0e7eb5c690516e52e3d97cd1fe`, de 27/11/2026. Clone raso: true, 1 commit visível |
| Versão | `version = "1.0.3b8"` (`pyproject.toml:7`); `README.md:18` exibe o mesmo valor em badge |
| Licença | MIT (`LICENSE:1-22`; `pyproject.toml:10`) |
| Linguagens | Python 3.12+ (núcleo, CLI, API), TypeScript/React (dashboard), Less/CSS, SQL (migrações), Shell, YAML (CI/Helm), HTML, Markdown, PowerShell (instalador Windows) |
| Arquivos versionados | 4060 |

Medição de tamanho (cabeçalho do clone):

| Ext. | Arquivos |
|---|---|
| .py | 1435 |
| .ts | 726 |
| .tsx | 608 |
| .md | 606 |
| .less | 160 |
| .svg | 141 |
| .png | 109 |
| .sql | 53 |
| .sh | 46 |
| .json | 27 |
| .yaml / .yml | 20 / 19 |
| .html | 7 |
| .mjs | 6 |
| .css | 5 |
| .ps1 | 3 |
| .toml | 3 |
| Outros (txt, gitignore, js, webp, npmrc, webm, gitattributes) | somam ~23 |

Diretórios dominantes: `dashboard/src` 1567 arquivos · `src/octop` 1371 · `tests/unit` 566 · `desktop/src` 104 · `tests/integration` 91 · `dashboard/public` 76.

## 2. Propósito e público

- **O código faz:** plataforma auto-hospedada de assistente de IA multiusuário. Um único processo Python (`pyproject.toml:111` → `octop.cli.main:cli`) serve dashboard web, CLI, canais de IM (Feishu, DingTalk, QQ, WeChat, Telegram, Discord, Slack, WhatsApp, WeCom), cron e API HTTP/WS. O usuário cria "experts" (agentes especializados), monta "teams" com coordenador + membros, e conecta outras instâncias Octop via Bridge.
- O README diz "smarter, self-hosted AI assistant — multi-user, multi-agent" (`README.md:6`), "digital life form that can operate in parallel" (`README.md:42`).
- **Público:** famílias e times pequenos que querem todos os dados em máquina própria; devs que delegam tarefas de codificação para OpenCode/Claude Code via ACP (`README.md:78-81`); operadores de NAS (FnOS) via pacotes `.fpk` (`README.md:232`).

## 3. Arquitetura e stack

O README descreve quatro bibliotecas reutilizáveis que o Octop compõe num processo só (`README.md:99-104`):

| Camada | Peça | Âncora |
|---|---|---|
| Runtime de agente | `octop-harness` (LangGraph) | `pyproject.toml:24` `octop-harness[all,cubesandbox-native,remote-backends]>=1.0.13` |
| Gateway de canais IM | `octop-gateway` | `pyproject.toml:27` |
| Memória hierárquica | `octop-memory` | `pyproject.toml:25` |
| Automação de browser | `octop-browser` (CDP) | `pyproject.toml:42` |
| Plano de controle | FastAPI + uvicorn | `pyproject.toml:14-15` |
| Frontend | React 18 + TS + Vite + Ant Design | `README.md:94` |
| Banco | SQLite WAL (default) ou PostgreSQL | `docs/architecture.md:108-111` |
| Agendamento | APScheduler | `pyproject.toml:21` |
| ACP | `agent-client-protocol` (via extra `octop-harness[acp]`) | `docs/acp.md:183` |

`OctopServer.start()` em `src/octop/infra/server.py` (`docs/architecture.md:38-63`) monta `PathLayout`, `SharedServices`, `ExpertCatalog`, `PluginManager`, `AgentManager` (registro global único, sem `AgentManager` por usuário), `Gateway`, `CronManager`, `UserManager`. FastAPI é anexado em `src/octop/launch.py` (`docs/architecture.md:41`); o factory `build_app` em `src/octop/api/app.py:110` monta ~60 routers (`src/octop/api/app.py:110-195`).

**Isolamento multiusuário:** cada request passa pelo middleware `install_jwt_auth` (`src/octop/api/app.py:16`); a propriedade `agents.user_id` é confrontada com o chamador no nível de linha (`docs/architecture.md:70-75`). Não há mais `AgentManager` por usuário.

**Bridge (colaboração entre instâncias):** módulo `src/octop/infra/bridge/` expõe WebSocket bidirecional + túnel HTTP genérico (`docs/bridge.md:23`). Agentes remotos são referenciados como `bridge:{connection_id}:{remote_agent_id}` (`docs/bridge.md:22`; parse em `src/octop/api/routers/chat/ws.py:72` via `parse_bridge_agent_id`).

## 4. Funcionalidades principais

**Experts e times.** `src/octop/api/routers/experts.py` serve templates bundled (`/api/experts`), market portal (`/api/experts/hub`), publicação de snapshots (`/api/agents/{id}/publish-expert` em `src/octop/api/routers/experts.py` [NÃO-VERIFICADO: linha não confirmada]) e instalação privada (`src/octop/api/routers/experts.py` [NÃO-VERIFICADO: linha não confirmada]). Times são experts com `kind=team` (`src/octop/infra/agents/teams/service.py:44-47`): mínimo 2 membros, manifest em `.octop/manifest.json` (`src/octop/infra/agents/teams/service.py:44`), host com ferramentas reduzidas a `agent_list`, `ask_agent`, memória, `current_time`, `send_file_to_user` (`src/octop/infra/agents/teams/service.py:42-51`). Criação de time em `src/octop/api/routers/teams.py` [NÃO-VERIFICADO: linha não confirmada].

**Canais IM.** Gateway `octop-gateway` unifica Feishu, DingTalk, QQ, WeChat, Telegram, Discord, Slack, WhatsApp, WeCom (`README.md:123`). Session keys no formato `<aid>:<channel_kind>:<platform_session>:<dm|group>` (`docs/architecture.md:89`).

**ACP bidirecional.**
- Inbound: `octop acp --agent main` sobe servidor ACP stdio (`docs/acp.md:91-99`).
- Outbound: runners globais por usuário em `settings.acp_runners:user:{id}`, toggle por agente em `config_json.acp.tool_enabled` (`src/octop/api/routers/acp.py:1-5`). Runners builtinos em `src/octop/api/routers/acp.py:26-37`: `opencode`, `codebuddy`, `claude_code`, `codex`, `kimi_code`, `cursor_cli`, `pi`, `qwen_code`.
- Permissão: `install_acp_permission_queue` (`src/octop/infra/agents/acp/permissions.py:19`) serializa `request_permission` sobrepostos num `asyncio.Lock` (`src/octop/infra/agents/acp/permissions.py:35-40`).
- Delegação: `delegation_note_for` injeta nota de `@mention` no prompt (`src/octop/infra/agents/acp/delegation.py:86-140`); escopo de ferramentas viram token URL-safe (`src/octop/infra/agents/acp/delegation.py:86-94`).

**Aprovação de ferramenta (HITL).** `HitlSessionPolicy` (`src/octop/infra/agents/security/hitl_session.py:48`) guarda por thread um bypass `ask | allow_all | allow_tools`. Store persiste em `threads.hitl_policy` (`src/octop/infra/agents/security/hitl_session.py:237-247`). O `apply_session_bypass` (`src/octop/infra/agents/security/hitl_session.py:300-329`) embrulha predicados `when` de ferramentas para pular o interrupt quando a thread tem bypass. Card do dashboard em `dashboard/src/pages/Chat/components/HitlApprovalCard.tsx` [NÃO-VERIFICADO: linha não confirmada] oferece Approve / Allow for this chat / Reject / Allow all.

**Tool guard (shell).** Regras YAML em `~/.octop/security/tool_guard/` (`SECURITY.md:25`); store em `src/octop/infra/agents/security/tool_guard_rules.py:20-79` lê do settings repo e espelha em arquivo (`src/octop/infra/agents/security/tool_guard_rules.py:42-52`). Painel admin em `dashboard/src/pages/Settings/Security/ToolGuardRulesPanel.tsx:31`. Router `src/octop/api/routers/security.py:63-108` controla política global (hitl, filesystem, pii, skill_scan, tool_guard) com permissões granulares (`src/octop/api/routers/security.py:20-33`).

**Mascaramento de PII.** Campo `pii` na política global (`dashboard/src/api/modules/security.ts:78-82`): `strategy: block | redact | mask | hash` com superfícies configuráveis. Persistido em `config_json` via `PUT /api/admin/security` (`src/octop/api/routers/security.py:71-108`).

## 5. Modelo de extensão / integrações / APIs expostas

- **HTTP REST + WS:** ~60 routers montados em `src/octop/api/app.py:246-331`. `/api/docs` Scalar desativado por default; habilita com `"enable_api_docs": true` (`README.md:113`).
- **Chat WS bidirecional:** `/api/agents/{aid}/chat/ws` em `src/octop/api/routers/chat/ws.py:54-308`. Trata `user_turn`, `subscribe`, `cancel`, `steer_remove`, `ping`. Para agentes `bridge:*` despacha para `_bridge_chat_ws` (`src/octop/api/routers/chat/ws.py:72-75`, implementação `:311-567`).
- **Bridge:** `BridgeManager` em `src/octop/infra/bridge/manager.py:338`. Conexões com `connection_id` ULID, senha criptografada no secret repo (`src/octop/infra/bridge/manager.py:660-672`), limite de 10 por usuário (`src/octop/infra/bridge/manager.py:399`). Túnel HTTP com allowlist de paths em `src/octop/infra/bridge/tunnel_policy.py` [NÃO-VERIFICADO: linha não confirmada] — só superfícies de agente (`/api/agents/...`) e read-only de composer/browser viewer.
- **Peer auth:** `login_peer` (`src/octop/infra/bridge/peer_auth.py:113-149`) faz POST em `/api/auth/login` da outra instância. Bloqueia redes link-local/metadata (`src/octop/infra/bridge/peer_auth.py:113-117`) e auto-conexão (`src/octop/infra/bridge/peer_auth.py:113-121`).
- **Plugins:** `octop plugin` instala em `~/.octop/plugins/`; seed de bundled em `docs/architecture.md:52`. Marketplace em octop.cloud (`README.md:163`).
- **Connectors OAuth/MCP:** gateway MCP interno em `src/octop/infra/connectors/gateway/protocol.py:15-68` (protocolo `2024-11-05` em `src/octop/infra/connectors/gateway/protocol.py:12`). Catálogo inclui Tencent Docs/Meeting/News, Notion, TickTick, OpenAlex, Obsidian, Dify (`README.md:415`).
- **MCP JSON-RPC:** handlers `initialize`, `tools/list`, `tools/call`, `ping` em `src/octop/infra/connectors/gateway/protocol.py:25-66`.

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Raiz de dados | `~/.octop/` | `README.md:476` |
| Config | `~/.octop/config.json` | `README.md:477` |
| DB controle | `~/.octop/octop.db` SQLite WAL ou PostgreSQL | `README.md:478`; `docs/architecture.md:108-111` |
| Segredos | `~/.octop/secrets/` (JWT secret, tokens de canal, senhas Bridge criptografadas) | `README.md:479`; `src/octop/infra/bridge/manager.py:660` |
| Workspace por agente | `~/.octop/agents/<agent_id>/` (SOUL.md, skills) | `README.md:480` |
| Tool guard rules | `~/.octop/security/tool_guard/*.yaml` | `README.md:481`; `src/octop/infra/agents/security/tool_guard_rules.py:32-37` |
| Logs | `~/.octop/logs/` | `README.md:482` |
| Venv | `~/.octop/venv/` (instalador uv) | `README.md:483` |
| Wrapper CLI | `~/.octop/bin/octop` | `README.md:484` |
| Backend de arquivos do agente | filesystem / Docker sandbox / PostgreSQL / COS / S3 via `BackendWorkspace` | `docs/architecture.md:122-131`; `README.md:56` |
| Memória portátil | biblioteca `octop-memory` separada; migra com workspace | `README.md:57`, `README.md:103` |
| Bridge connections | tabela `bridge_connections` (`docs/bridge.md:87`): `connection_id`, `owner_user_id`, `peer_base_url`, `peer_username`, `password_encrypted`, `access_token_encrypted` | `docs/bridge.md:89-99` |
| Teams | `agents.kind = team`, membros em `.octop/manifest.json` do workspace do host (`docs/expert-teams.md:57-68`) | `docs/expert-teams.md:60-68` |
| HITL bypass | coluna `threads.hitl_policy` (JSON) + cache em `HitlSessionPolicyStore._cache` | `src/octop/infra/agents/security/hitl_session.py:213-236` |

## 7. Segurança

Avaliação apenas pelo que se leu no clone (nenhum binário executado). **threat-db/OSV não foram consultados nesta rodada.**

- **Auth:** JWT com sliding renewal em `src/octop/api/middleware/jwt_auth.py:66-74`; cabeçalho `X-Octop-Access-Token` na resposta. Login suporta captcha (`src/octop/api/routers/auth.py:101-110`), LDAP (`src/octop/api/routers/auth.py:153-172`) com throttle por usuário/IP, MFA (`src/octop/api/routers/auth.py:218-221`), WebAuthn (`pyproject.toml:59`), OIDC/OAuth (routers dedicados em `src/octop/api/app.py:180-181`).
- **Segredos:** senhas Bridge criptografadas via `encrypt_payload(secret_repo, ...)` (`src/octop/infra/bridge/manager.py:660-661`); senhas locais com `argon2-cffi` (`pyproject.toml:22`).
- **Rede do Bridge:** bloqueia URL cujo host resolve para `169.254.0.0/16`, `fe80::/10` ou `::ffff:169.254.0.0/112` (`src/octop/infra/bridge/peer_auth.py:110-114`); recusa auto-conexão comparando identidade canônica (`src/octop/infra/bridge/peer_auth.py:110-118`). WS inbound exige token e permissão `bridge` (`src/octop/api/routers/bridge.py:740-774`).
- **Túnel HTTP:** allowlist de paths em `src/octop/infra/bridge/tunnel_policy.py:83-121`; shared viewers limitados a writes de conversa (`src/octop/infra/bridge/tunnel_policy.py:72-80`).
- **Shell:** tool guard YAML com catálogo de regras (`src/octop/api/routers/security.py:159-201`); HITL com bypass por thread (`src/octop/infra/agents/security/hitl_session.py:48-91`).
- **PII:** política com estratégias `block/redact/mask/hash` (`dashboard/src/api/modules/security.ts:20-24`).
- **Skill scan:** policy `off | warn | block` (`dashboard/src/api/modules/security.ts:26-28`).
- **CI:** GitHub Actions em `.github/workflows/ci.yml` com lint + typecheck + pytest em Python 3.12, typecheck + test no dashboard, build de wheel + verificação do console script em Linux e Windows, lint+render do chart Helm, live tests com secrets (`LIVE_OPENAI_API_KEY`, conectores Tencent, WeChat iLink, Feishu) só no repo principal (`.github/workflows/ci.yml:182-184`). Nenhum step de SAST/OSV/dependabot visível no workflow.
- **Binários versionados:** wheel publicado no PyPI (`README.md:19`); `hatch` faz build (`pyproject.toml:1-3`). Desktop empacotado em `.exe/.dmg/.tar.gz`, FnOS em `.fpk` (`README.md:227-232`).
- **Telemetria:** não vi chamadas de analytics/PostHog/Sentry nos arquivos lidos [NÃO-VERIFICADO no resto do repo].
- **CORS:** configurável via `config.cors_origins` (`src/octop/api/app.py:129-139`); credenciais permitidas.

## 8. Pontos fracos / riscos observados na leitura

- **Processo único:** toda a stack (API, gateway, cron, bridge, chat) roda num Python. Falha de um componente leva o resto (`docs/architecture.md:32-34`).
- **Bridge simétrica:** senha fica criptografada no secret repo; se o operator perder o secret repo, conexões precisam ser refeitas.
- **SQLite como default:** OK para família/time pequeno, mas WAL + múltiplos writers de Bridge/cron podem gargalar; a saída é PostgreSQL opcional (`docs/architecture.md:109-116`).
- **Times em Beta:** `docs/expert-teams.md` lista como não-meta "harness inbox out-of-process persistence (restarting drops in-flight tasks)" (`docs/expert-teams.md:162`) — jobs em trânsito se perdem em restart.
- **ACP depende de CLI externa:** cada runner (opencode, codebuddy, claude, codex, kimi, cursor, pi, qwen) precisa estar instalado no host; o `probe` apenas verifica se o binário responde ao `initialize` (`docs/acp.md:40-53`).
- **Permissões granulares** (`security_hitl`, `security_filesystem`, `security_pii`, `security_skill_scan`, `security_tool_guard` em `src/octop/api/routers/security.py:20-26`) exigem admin com permissões específicas; configuração inicial é fácil de deixar aberta.

## 9. Licença e distribuição

- MIT (`LICENSE:1-22`): permite cópia, modificação, sublicenciamento, uso comercial, desde que mantido o aviso de copyright.
- Distribuição: wheel PyPI (`pip install octop`), instalador one-line em `download.octop.cloud/octop/scripts/{install.sh,install.ps1,install.bat}` (`README.md:191-206`), Docker (`deploy/docker/docker-compose.yml`, `deploy/docker/docker-compose.cn.yml` para mirror China), Helm OCI `oci://ghcr.io/tencentcloud/octop/charts/octop` (`README.md:298`), desktop NSIS/dmg/tar.gz e FnOS `.fpk`.
- O wheel inclui o dashboard pré-buildado (`pyproject.toml:124`) e seeds de experts/plugins/subagents (`pyproject.toml:125-128`).

## 10. O que foi lido / ficou de fora

**Lidos integralmente:** `README.md` (1-500), `LICENSE`, `pyproject.toml`, `SECURITY.md`, `docs/acp.md`, `docs/expert-teams.md`, `docs/bridge.md`, `docs/architecture.md`, `src/octop/__main__.py`, `src/octop/api/app.py`, `src/octop/api/middleware/jwt_auth.py`, `src/octop/api/routers/auth.py`, `src/octop/api/routers/acp.py`, `src/octop/api/routers/bridge.py`, `src/octop/api/routers/teams.py`, `src/octop/api/routers/security.py`, `src/octop/api/routers/chat/ws.py`, `src/octop/infra/agents/acp/permissions.py`, `src/octop/infra/agents/acp/delegation.py`, `src/octop/infra/agents/security/hitl_session.py`, `src/octop/infra/agents/security/tool_guard_rules.py`, `src/octop/infra/agents/teams/service.py`, `src/octop/infra/bridge/peer_auth.py`, `src/octop/infra/bridge/tunnel_policy.py`, `src/octop/infra/connectors/gateway/protocol.py`, `dashboard/src/api/modules/acp.ts`, `dashboard/src/api/modules/security.ts`, `dashboard/src/api/modules/teams.ts`, `dashboard/src/pages/Chat/components/HitlApprovalCard.tsx`, `dashboard/src/pages/Settings/Security/ToolGuardRulesPanel.tsx`, `.github/workflows/ci.yml`.

**Lidos parcialmente:** `src/octop/api/routers/experts.py` (1-900/1162), `src/octop/infra/agents/teams/team_manager.py` (1-900/3047), `src/octop/infra/bridge/manager.py` (1-900/2824).

**Fora da leitura:** os outros ~3700 arquivos (tests/unit, tests/integration, desktop/src, dashboard/src restantes, connectors específicos, skills, plugins bundled, subagent library, migrations SQL, deploy/helm templates, scripts de instalação nativa Windows, módulos `infra/gateway/*`, `infra/db/*`, `infra/users/*`, `infra/market/*`, `infra/memory/*`, roteadores `chat/turn.py`, `browser/*`, `desktop/*`, `terminal/*`). Linhas de implementação de `BackendWorkspace`, `Gateway.channel_manager`, `HarnessProcessor`, e modelos de DB não foram vistas.

## 11. Para o zylos-next (F34)

Licença MIT do Octop permite portar código para o zylos-next com atribuição do copyright original. Como o sistema do zylos é Rust, os trechos abaixo são referência de desenho — não há transplante literal.

| Item F34 34.15 | O que o Octop entrega | O que o zylos ainda não tem | Vale portar (ideia / código) |
|---|---|---|---|
| **Assistente multiusuário auto-hospedado** | Processo único em `~/.octop/` serve dashboard + CLI + IM + cron (`README.md:65-69`). Setup wizard `octop init` cria SQLite, JWT secret e admin (`README.md:260`). | Zylos é runtime pessoal multiagente; não há control plane multiusuário, wizard de bootstrap, nem separação admin/usuário. | **Ideia.** Adotar a noção de "plano de controle em SQLite por default, PostgreSQL opcional" e um subcomando `zylos-next init` que gera `~/.zylos/{config.toml, secrets, agents/}`. Não copiar FastAPI — o zylos já tem HTTP próprio em Rust. |
| **Canais (IM multi-plataforma)** | `octop-gateway` normaliza Feishu/DingTalk/QQ/WeChat/Telegram/Discord/Slack/WhatsApp/WeCom numa única pipeline (`README.md:102`; `docs/architecture.md:58-60`). Session key `<aid>:<channel_kind>:<platform_session>:<dm\|group>` (`docs/architecture.md:89`). | Zylos hoje fala MCP/stdio e terminal. Sem bridge de IM, sem normalização de mensagem. | **Ideia forte.** Copiar a modelagem de session key e o contrato de `ChannelManager` em Rust como trait `Channel` com `enqueue(session_key, inbound)`. Os adaptadores de cada IM são reimplementação obrigatória (SDKs diferentes). Licença MIT permite reimplementar inspirado. |
| **Experts (biblioteca + market + publicação)** | Templates bundled em `infra/agents/experts/library/`; market portal em octop.cloud; publicação de snapshot imutável de workspace (`src/octop/api/routers/experts.py:658-752`). `kind=expert` vs `kind=team`. | Zylos tem agentes/skills, mas não tem "expert" como unidade empacotável nem market. | **Ideia + alguns arquivos de manifesto.** O formato `.octop/manifest.json` (`docs/expert-teams.md:63-68`) pode virar `zylos-expert.toml` com `kind`, `members`, `welcome_message`, `quick_prompts`. O código de snapshot (`materialize_snapshot`, `preview_paths_from_expert_dir`) é Python específico — refazer em Rust usando `tar`/`zip`. |
| **Colaboração entre instâncias (Bridge)** | Bridge WS + túnel HTTP genérico, `connection_id` ULID, senhas criptografadas, allowlist de paths (`src/octop/infra/bridge/tunnel_policy.py` [NÃO-VERIFICADO: linha não confirmada]), `bridge:{conn}:{agent}` ID rewriting (`src/octop/api/routers/chat/ws.py:134`). | Zylos não tem federação/bridge entre instâncias. | **Candidato prioritário.** O desenho `tunnel_policy` (regex por família de path + verb) traduz direto para um `axum` middleware em Rust. A criptografia de credenciais usa o mesmo `SecretRepo` — portar o padrão "blob cifrado no plano de controle, plain em memória só no momento do dial". O peer URL bloqueio de link-local (`src/octop/infra/bridge/peer_auth.py` [NÃO-VERIFICADO: linha não confirmada]) é uma boa prática para trazer. |
| **Isolamento por JWT** | Middleware em `src/octop/api/middleware/jwt_auth.py:33-74` com sliding renewal, cache em `request.state.octop_user`, allowlist de rotas isentas. Propriedade verificada por `agents.user_id` na linha (`docs/architecture.md:70-75`). | Zylos usa tokens próprios por runtime, mas não tem multiusuário JWT nem per-row ownership. | **Código portável em ideia.** O padrão "middleware injeta `octop_user` → cada handler chama `assert_agent_owner(row, user)`" é trivial em axum (`Extension<User>`). Sliding renewal via header `X-Zylos-Access-Token` também. Usar crate `jsonwebtoken` + argon2 para senhas. |
| **Aprovação de ferramenta (HITL)** | `HitlSessionPolicy { mode: ask|allow_all|allow_tools, tools }` por thread, persistida em `threads.hitl_policy` (`src/octop/infra/agents/security/hitl_session.py:48-91`). `apply_session_bypass` embrulha `when` de cada ferramenta (`src/octop/infra/agents/security/hitl_session.py:300-329`). Card UI com Approve / Allow for this chat / Reject / Allow all (`dashboard/src/pages/Chat/components/HitlApprovalCard.tsx` [NÃO-VERIFICADO: linha não confirmada]). Queue de `request_permission` ACP serializada em `asyncio.Lock` (`src/octop/infra/agents/acp/permissions.py:28-42`). | Zylos tem approval gates por tool call, mas sem bypass por sessão inteira, sem política por thread, sem fila de permissões sobrepostas. | **Ideia + contrato.** Implementar `HitlSessionPolicy` como enum Rust `enum Bypass { Ask, AllowAll, AllowTools(HashSet<ToolName>) }` armazenado por `thread_id` no estado do runtime. O serializador de ACP (`ACPHostedClient.request_permission`) sugere que o zylos também precisa de um `tokio::sync::Mutex` em volta de pedidos de approval concorrentes — bug real que o Octop resolveu. |
| **Mascaramento de PII** | Política `pii.strategy ∈ {block, redact, mask, hash}` com `surfaces[]` (`dashboard/src/api/modules/security.ts` [NÃO-VERIFICADO: linha não confirmada]), persistida na política global. | Zylos não tem camada dedicada de PII. | **Ideia.** Construir middleware de tool input/output em Rust que aplica regex + NER leve (crate `presidio`-style) antes de o payload chegar ao modelo e depois da resposta. Estratégias `block/redact/mask/hash` mapeiam 1:1. |
| **ACP (inbound + outbound)** | `octop acp --agent main` sobe servidor stdio (`docs/acp.md:91-99`); runners outbound globais por usuário (`src/octop/api/routers/acp.py:177-181`), probe/install/ask no host (`src/octop/api/routers/acp.py:177-234`), `session_modes` com detecção de modos "yolo"/"bypass" (`dashboard/src/api/modules/acp.ts` [NÃO-VERIFICADO: linha não confirmada]). Delegação `@mention` injetando nota (`src/octop/infra/agents/acp/delegation.py:86-140`). | Zylos já fala ACP, mas sem catálogo de runners, sem probe de host, sem `session_modes`, sem delegação por `@mention` entre experts. | **Código quase direto.** O runner registry é JSON sobre filesystem/settings — portar `ACPRunnerBody` (`src/octop/api/routers/acp.py:42-49`) para `serde` Rust. O `delegation_note_for` é puramente textual e pode ser reimplementado tal qual em Rust para dar ao LLM a dica "o usuário citou @Fulano, chame ask_agent". |

**Resumo do que vale portar primeiro:** (1) política de bypass HITL por sessão, (2) fila serializada de `request_permission` em ACP, (3) allowlist de paths para túnel/bridge, (4) bloqueio de URL link-local/metadata em conexões federadas, (5) modelagem de session key de canal IM. Tudo MIT, tudo atribuindo TencentCloud/Octop.

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 147 |
| Corretas de primeira | 122 |
| Realocadas para a linha real do símbolo | 13 |
| Caminho corrigido | 2 |
| Rebaixadas para [NÃO-VERIFICADO] | 10 |
| Problemas restantes após o conserto | 0 |
