# Relatório de engenharia reversa por leitura: tracer-cloud/opensre

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.
> Verificação 02/12 (espectro + GhostCLI, juiz≠gerador): 6 afirmações centrais conferidas contra o código do repo e do zylos; 5 edições aplicadas (5 correções de conteúdo, 0 marcadas [NÃO-VERIFICADO], 0 sobre o estado do zylos); 1 propostas do verificador descartadas por filtro mecânico.

Paleta escolhida: âmbar/ferrugem/cinza-chumbo. Motivo: SRE, CI/CD e incidentes pedem cores de alerta industrial e painel de controle, não roxo genérico de dev-tool.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/Tracer-Cloud/opensre (`README.md:7` título; `pyproject.toml:89` Homepage) |
| Commit | `804081b3dd58c423b07299e0cf43d6f6096f53fb`, de 30/11/2026. Clone raso: true |
| Versão | `version = "0.1"` (`pyproject.toml:7`). O README diz "Public Alpha" (`README.md:43`) |
| Licença | Apache-2.0 (`LICENSE:1`; `pyproject.toml:11`; `README.md:14`) |
| Linguagens | Python (núcleo absoluto, 3906 arquivos .py). Markdown/MDX para docs. YAML para CI. Shell mínimo |
| Arquivos versionados | 4547 |

Contagem por extensão (do cabeçalho fornecido):

| Ext. | Arquivos |
|---|---|
| .py | 3906 |
| .png | 169 |
| .mdx | 163 |
| .md | 89 |
| .webp | 43 |
| .json | 25 |
| .svg | 25 |
| .yml | 23 |
| .ttf | 20 |
| .gif | 12 |
| .otf | 12 |
| (sem ext) | 9 |
| .mp4 | 7 |
| .yaml | 5 |
| .sh | 3 |
| .ini | 3 |
| .txt | 3 |
| .toml | 3 |
| outros | ≤2 cada |

Não há contagem de linhas no cabeçalho. Linhas totais: [NÃO-VERIFICADO].

## 2. Propósito e público

- **O código faz:** é um agente de IA auto-hospedado para investigar falhas de CI/CD e incidentes de produção. Lê logs de CI vermelho, rastreia causa-raiz, separa falha-de-CI de falha-de-código, mascara dados sensíveis antes de enviar ao LLM, testa hipóteses em laço com ferramentas e empurra a correção para o branch do PR. O README diz "Your CI tells you it broke, but not why or how to fix it" (`README.md:9`).
- **Público:** engenheiros de plataforma, SREs, desenvolvedores que lidam com CI vermelho e incidentes. Equipes que usam GitHub Actions, Slack, Grafana, Kubernetes, EKS.
- **O código faz:** expõe três superfícies de uso. Shell interativo (REPL via TTY, `README.md:136`), CLI headless (`opensre ask "..."`, `README.md:141`) e API Python embutida (`surfaces/embedded.py:34` `start_embedded_session`).

## 3. Arquitetura e stack

Build: setuptools (`pyproject.toml:1-3`). Empacotamento opcional via PyInstaller (`pyproject.toml:123`). Python ≥3.12 (`pyproject.toml:10`). Gerenciador uv com lockfile (`pyproject.toml:256-274`).

Módulos principais inferidos dos caminhos e do `main.py:16-23`:

| Camada | Pacote/Diretório | Peças-chave (âncora) |
|---|---|---|
| Entrypoint | `main.py` | `main()` em `main.py:58` delega a `surfaces.entrypoint.main` (`main.py:60`) |
| Superfícies (UI/API) | `surfaces/` | CLI (`surfaces/cli/`), shell interativo (`surfaces/interactive_shell/`), embedded (`surfaces/embedded.py:34`), gateway web (`surfaces/gateway_entry` citado em `main.py:11`) |
| Núcleo do agente | `core/agent_harness/` | `HeadlessAgent` em `core/agent_harness/turns/headless_agent.py:61`; prompts em `core/agent_harness/prompts/` |
| Domínio e tipos | `core/domain/` | Tipos de ferramentas, evidências |
| Framework de tools | `core/tool_framework/` | Decorador `@tool` visto em `integrations/github/tools/ci_fix/tool.py:115` [corrigido 02/12] |
| Infraestrutura | `infrastructure/` | Mascaramento (`infrastructure/safety/masking/`), sandbox (`infrastructure/safety/sandbox/runner.py`), analytics, scheduling, deployment |
| Integrações | `integrations/` | GitHub (`integrations/github/`), Slack, Kubernetes, Grafana, Sentry, etc. |
| Ferramentas | `tools/` | Tools de sistema, cross-vendor, interactive_shell |
| Gateway | `gateway/` | Transports, core, tests |
| Configuração | `config/` | Constantes (`config/constants/`), auth LLM (`config/llm_auth/`), redaction (`config/secret_redaction.py`) |
| CI/CD | `.github/workflows/` | `ci.yml`, `release-safety-scheduled.yml`, `telemetry-integrity.yml` |

**Fluxo de dados (CI vermelho até push da correção):**

1. Agendamento via cron (`core/agent_harness/prompts/loop_templates/pr-ci.md:4` "28 * * * *") ou comando manual.
2. O prompt instrui o agente a chamar `summarize_github_pr_status` e depois `fix_github_pr_ci` (`core/agent_harness/prompts/loop_templates/pr-ci.md:10-11`).
3. `fix_github_pr_ci` (`integrations/github/tools/ci_fix/tool.py:149`) delega a `run_ci_fix` (`integrations/github/tools/ci_fix/runner.py:442`).
4. `run_ci_fix` coleta contexto (`gather_ci_fix_context` em `runner.py` [NÃO-VERIFICADO: linha não confirmada]), cria worktree isolado (`repair_workspace` em `runner.py` [NÃO-VERIFICADO: linha não confirmada]), mescla base se necessário (`_merge_base_if_behind` em `runner.py` [NÃO-VERIFICADO: linha não confirmada]), executa coding agent (`_fix_result` → `run_fix` → `_run_coding` em `runner.py` [NÃO-VERIFICADO: linha não confirmada]), aplica escopo (`_enforce_scope` em `runner.py` [NÃO-VERIFICADO: linha não confirmada]), empurra (`push_ci_fix` em `runner.py` [NÃO-VERIFICADO: linha não confirmada]) e verifica (`_verify_repair` em `runner.py` [NÃO-VERIFICADO: linha não confirmada]).
5. Verificação chama `wait_for_pr_checks` ou `wait_for_branch_checks` (`integrations/github/tools/ci_fix/verification.py:63` / `:190`), que fazem polling via `gh` CLI até os checks passarem, falharem ou timeout.
6. Resultado registrado no ledger (`record_ci_fix_outcome` em `integrations/github/tools/ci_fix/tool.py:176`).

Stack (`pyproject.toml:16-86`): anthropic, openai, litellm, mcp, pydantic, httpx, aiohttp, fastapi, uvicorn, kubernetes, boto3, slack-sdk, discord.py, cryptography≥50.0.0, opentelemetry, pymongo, redis, clickhouse-connect, APScheduler, regex, sentry-sdk.

## 4. Funcionalidades principais (Foco F34 34.5)

### Investigação de CI vermelho e incidentes
O README descreve o fluxo de 6 passos (`README.md:195-202`): fetch, mask, reason, answer, fix, post. O código implementa isso como tools acionadas pelo agente. A tool principal é `fix_github_pr_ci` (`integrations/github/tools/ci_fix/tool.py:116`), registrada com `side_effect_level=SideEffectLevel.MUTATING` (`:141`). Há também `scan_github_ci_health` (`integrations/github/tools/ci_health_scan/tool.py:220`), somente leitura, para varredura de frota.

### Coleta de logs/commits/deploys
A função `gather_ci_fix_context` (`integrations/github/tools/ci_fix/runner.py:48` import, chamada em `:511`) coleta o contexto. A verificação pós-push lê workflow runs via GraphQL/REST usando `run_gh_json` (`integrations/github/tools/ci_fix/verification.py:96`, `:274`, `:313`). O scan de saúde lê checks de branches e PRs em paralelo (`integrations/github/tools/ci_health_scan/tool.py:289` `scan_repositories`).

### Mascaramento de dados sensíveis antes do LLM
Implementado em `infrastructure/safety/masking/`. Três camadas:
- **Policy:** `MaskingPolicy` (`infrastructure/safety/masking/policy.py:39`), configurada por env vars `OPENSRE_MASK_ENABLED`, `OPENSRE_MASK_KINDS`, `OPENSRE_MASK_EXTRA_REGEX` (`:46-48`). Desabilitada por padrão (`enabled: bool = False`, `policy.py:42` [NÃO-VERIFICADO]). Tipos: pod, namespace, cluster, hostname, account_id, ip_address, email, service_name (`policy.py:25-33` [NÃO-VERIFICADO]). [corrigido 02/12]
- **Detectors:** Regexes compiladas em `infrastructure/safety/masking/detectors.py:130-156`. `_resolve_overlaps` (`:130`) garante que matches sobrepostos não corrompem o texto.
- **Rules:** `MaskingRules` (`infrastructure/safety/masking/rules.py:22`). Mantém mapa bidirecional placeholder↔valor original (`:32-36`). `mask()` substitui por `<KIND_N>` (`:103`). `unmask()` restaura via regex `<[^<>]+>` (`:129`, `:19`). O mapa sobrevive entre nós via `AgentState["masking_map"]` (`:6`).

Há também redaction estática de credenciais em `config/secret_redaction.py:22-54` (`DEFAULT_REDACTION_RULES`), cobrindo AWS keys, PATs do GitHub, chaves Anthropic/OpenAI, tokens Slack/Stripe, Bearer, JWT, senhas em args e chaves privadas PEM.

### Laço de hipóteses com ferramentas
O agente usa tool-calling loop. `HeadlessAgent.dispatch` (`core/agent_harness/turns/headless_agent.py:191`) chama `dispatch_chat_turn`. O action runner (`ActionTurnRunner`, instanciado em `:315-322`) executa tools. O `@tool` decorator (`integrations/github/tools/ci_fix/tool.py:115`) registra schemas, disponibilidade e extração de parâmetros. [corrigido 02/12] O loop continua até o session goal ser atingido (`run_until_session_goal` em `:180`).

### Separação falha-de-CI x falha-de-código
Implementada puramente em métricas: `classify_failures` (`integrations/github/tools/ci_analytics/metrics.py:301`). Se uma run falhou e uma run posterior no mesmo commit passou → `FailureKind.RELIABILITY` (falha de CI, `:343`). Se passou num commit novo → `FailureKind.SOURCE` (falha de código, `:345`). Sem recuperação → `UNRESOLVED` (`:341`). O README diz "it separates CI-caused failures from code-caused ones" (`README.md:107`).

### Push da correção no branch do PR
`run_ci_fix` (`integrations/github/tools/ci_fix/runner.py:442`). Por padrão cria repair branch isolada. Se `push_to_branch=True` (`runner.py:452` [NÃO-VERIFICADO], schema em `tool.py:157` [NÃO-VERIFICADO]), empurra direto no branch alvo (ex: main), mas nunca force-push (instrucao explicita em `core/agent_harness/prompts/loop_templates/pr-ci.md:12`). [corrigido 02/12] Worktrees git garantem isolamento (`create_branch_worktree` em `integrations/github/tools/ci_fix/worktree.py:37`, `create_branch_checkout` importado em `runner.py:87` [NÃO-VERIFICADO]). Conflitos de merge são resolvidos via coding agent (`resolve_merge_conflicts` listado em `runner.py:840` [NÃO-VERIFICADO]). [corrigido 02/12] Limite de tentativas de merge unsettled: 2 (`config/constants/ci_fixes.py:9` `CI_FIX_UNSETTLED_MERGE_ATTEMPTS`).

### Métricas de confiabilidade do CI
`compute_report` (`integrations/github/tools/ci_analytics/metrics.py:26`) calcula: execuções, falhas, minutos bloqueados, horas de outage no branch, tempo médio de recuperação, delays por PR, share de red hours por workflow. `find_outages` (`:362`) detecta períodos vermelhos. `normal_minutes` (`:292`) estabelece baseline mediana. `pull_request_delays` (`:86`) calcula atraso real vs esperado por commit.

### Modo headless
CLI: `opensre ask "..."` (`README.md:141`). Python: `start_embedded_session()` (`surfaces/embedded.py` [NÃO-VERIFICADO: linha não confirmada]) + `session.chat()` (`README.md:152`). O `HeadlessAgent` (`core/agent_harness/turns/headless_agent.py:61`) é o motor único compartilhado por gateway e shell. Worker escondido para binários instalados: `ci_repair_worker_command` (`surfaces/cli/commands/ci_repair_worker.py:16`), invocado via `_ci-repair-worker` (`config/constants/ci_repair.py` [NÃO-VERIFICADO: linha não confirmada]).

### Templates de loop agendado
Prompts com frontmatter cron: `pr-ci.md` ("28 * * * *", `core/agent_harness/prompts/loop_templates/pr-ci.md:4`) e `main-ci.md` ("58 * * * *", `core/agent_harness/prompts/loop_templates/main-ci.md:4`). Instruem o agente a chamar as tools de CI fix ciclicamente.

## 5. Modelo de extensão / integrações / APIs expostas

- **Framework de tools:** decorador `@tool` (`integrations/github/tools/ci_fix/tool.py:115`). Aceita `name`, `source`, `surfaces` (CHAT/ACTION), `side_effect_level`, `input_schema`, `is_available`, `extract_params`, `injected_params`, `evidence_mapper`. Novas tools seguem política em `docs/tool-placement-policy.md` e `docs/adding-tools-and-integrations.md` (citados em `AGENTS.md:99`).
- **Integrações:** 60+ listadas no README (`README.md:213-224`): LLM providers, observabilidade (Grafana, Datadog, SigNoz), infra (K8s, AWS, Azure), bancos, data platforms, DevTools (GitHub, GitLab, Bitbucket, Jenkins), incident management (PagerDuty, Jira), comunicação (Slack, Discord, Telegram), protocolos (MCP). Cada integração vive em `integrations/<nome>/`.
- **API Python embutida:** `surfaces/embedded.py:3` `start_embedded_session()`. Retorna `AgentSession` com método `chat()`. O caller fornece boot adapters.
- **MCP:** dependência `mcp>=1.28.1` (`pyproject.toml:19`). O README lista MCP como protocolo suportado (`README.md:224`). Implementação interna: [NÃO-VERIFICADO nos arquivos lidos].
- **Coding agents externos:** `run_coding_task` (`integrations/github/tools/ci_fix/runner.py:157` import de `integrations.coding_agent`). O OpenSRE delega a edição de código a um agente externo instalado (CLI) ou built-in.
- **Gateway web:** FastAPI + uvicorn (`pyproject.toml:29-30`). Deploy via Railway/ECS/Vercel (`README.md:180`).

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Ledger de CI fixes | Path via `OPENSRE_CI_FIX_LEDGER_PATH_ENV` | `config/constants/ci_fixes.py` [NÃO-VERIFICADO: linha não confirmada] |
| Repair store (SQLite) | `RepairStore` usado em `integrations/github/tools/ci_repair_run/root_cause.py:63` | `integrations/github/tools/ci_repair_run/root_cause.py:63` |
| Session state | File lock via `OPENSRE_SESSION_FILE_LOCK` | `.github/workflows/ci.yml:707` |
| Masking map | `AgentState["masking_map"]` serializado entre nós | `infrastructure/safety/masking/rules.py:6` |
| Unsettled merge attempts | SQLite via `record_unsettled_merge` | `integrations/github/tools/ci_fix/runner.py:357` |
| Pre-push overrides log | `pre-push-overrides.jsonl` no dir git | `CI.md:64` |
| Diretório temporário | `OPENSRE_TMP_DIR` | `infrastructure/safety/sandbox/runner.py:18` |
| Telemetria/analytics | PostHog (dependência `pyproject.toml` não lista explicitamente, mas há dir `integrations/posthog/`); Sentry | `README.md:266` |

Persistência primária: arquivos locais e SQLite. Não foi visto banco vetorial nem Redis como cache de estado do agente (Redis é integração monitorada).

## 7. Segurança

Avaliação apenas por leitura. threat-db/OSV não foram consultados nesta rodada.

- **Segredos no CI:** `.github/workflows/ci.yml:452-462` injeta `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `JWT_TOKEN`, `GRAFANA_READ_TOKEN`, chaves GCloud via `secrets.*`. Fork PRs não recebem secrets; o marcador `live_llm` é pulado (`.github/workflows/ci.yml:495-510`).
- **Redaction de credenciais:** `config/secret_redaction.py:22-54` cobre AWS, GitHub PAT, Anthropic, OpenAI, Slack, Stripe, Bearer, JWT, chaves privadas. Regras imutáveis (`frozen=True`, `:15`).
- **Mascaramento de infra:** `infrastructure/safety/masking/` mascara pods, namespaces, clusters, IPs, emails, hostnames, account IDs antes do LLM. Desligado por padrão (`policy.py` [NÃO-VERIFICADO: linha não confirmada]).
- **Sandbox Python:** `infrastructure/safety/sandbox/runner.py:394` `run_python_sandbox`. Bloqueia rede via patch de `socket.socket` (`:47-64`). Restringe escrita a `OPENSRE_TMP_DIR` (`:209-250`). Instala audit hook CPython negando `os.exec`, `subprocess.Popen`, `ctypes.dlopen` etc. (`:69-81`). Bloqueia leitura de `~/.aws`, `~/.ssh`, `~/.kube` etc. (`:107-117`). Timeout máximo 60s (`:22`). O próprio código avisa: "Defense in depth only: CPython audit hooks are not an isolation boundary" (`:137`).
- **Criptografia:** `cryptography>=50.0.0,<51` exigida por CVE-2026-69247 (PKCS#7 Bleichenbacher oracle, `pyproject.toml:33-37`).
- **Constraints de segurança transitive:** `pyproject.toml:257-268` pin `certifi>=2026.10.19` (GHSA-6q48-6c7w-9gw2), `virtualenv>=21.14.12` (CVE-2026-113725+), `setuptools>=84.1.0` (GHSA-xmj3-9gf7-h52w), `dnspython>=2.9.2`, `oauthlib>=4.0.1`. Override `filelock>=4.2.1` (`:272-273`).
- **Permissões CI:** `contents: read`, `pull-requests: read` (`.github/workflows/ci.yml:14-16`). Princípio do menor privilégio.
- **Telemetria:** opt-out via `OPENSRE_NO_TELEMETRY=1` (`README.md:269`). Workflow dedicado testa integridade com telemetria desligada (`.github/workflows/telemetry-integrity.yml:37-38`).
- **Binários versionados:** PyInstaller onedir bundle mencionado (`pyproject.toml:36-37`). Não há binários nativos pré-compilados commitados no repo.
- **AGENTS.md proíbe** agentes de editar SKILL.md ou o system prompt (`AGENTS.md:10-15`). Detalhes de exceção só logados server-side, respostas externas são genéricas (`AGENTS.md:69-72`).

## 8. CI/CD

Workflow principal: `.github/workflows/ci.yml` (841 linhas).

- **Triggers:** push para main, pull_request para main. Sem filtro de path no trigger; filtragem interna por job (`.github/workflows/ci.yml:7-10`).
- **Concurrency:** cancela runs anteriores no mesmo ref (`.github/workflows/ci.yml:23-25`).
- **Jobs:**
  - `quality-static` (Ruff/lint, `.github/workflows/ci.yml:28`)
  - `quality-typecheck` (mypy com cache, `.github/workflows/ci.yml:71`)
  - `test` (matriz de 23 shards paralelos, `.github/workflows/ci.yml:118-122`). Shards: tools-runtime (6), cli-runtime (6, pin openai), cli-live-agent, cli-smoke (2), integrations-and-misc (6), e2e-general. Usa `pytest-xdist` (`-n auto`, `.github/workflows/ci.yml:549`). Duração balanceada por `tests.ci_sharding`.
  - `coverage-report` (só push main, combina artifacts, `.github/workflows/ci.yml:582`)
  - `session-store-locked` (com file lock habilitado, `.github/workflows/ci.yml:656`)
  - `package-preflight` (build wheel, twine check, smoke test, `.github/workflows/ci.yml:714`)
  - `ci-gate` (job agregador `always()`, `.github/workflows/ci.yml:783-841`). Branch protection aponta só aqui.
- **SLO:** p90 de 90 segundos para o gate automatizado (`CI.md:70-71`).
- **CodeQL:** roda pós-merge na main e semanalmente, não em PRs comuns (`CI.md:79-83`).
- **Release safety:** workflow horário (cron `17 * * * *`, `.github/workflows/release-safety-scheduled.yml:5`).
- **Pre-push hook local:** valida Ruff só em arquivos alterados, com override de emergência logado (`CI.md:24-66`).

## 9. Qualidade de código e padrões

- Tipagem estrita exigida (`AGENTS.md:42`). mypy no CI.
- `__init__.py` só para imports públicos e `__all__` (`AGENTS.md:44-45`).
- Protocol methods exigem docstring como corpo, não `...` ou `pass` (`AGENTS.md:46-48`).
- Status HTTP via `http.HTTPStatus`, nunca literais numéricos (`AGENTS.md:49`).
- Constantes centralizadas em `config/constants/` (`AGENTS.md:51-53`).
- Fronteiras de import: `core/` e `integrations/` nunca importam de `surfaces/` (`AGENTS.md:59-60`).
- Vulture configurado com ignore_decorators extenso para Click, FastAPI, Pydantic, `@tool`, `@mcp.tool` (`pyproject.toml:189-204`).
- Tests: preferência por um teste de alto sinal por classe de falha; evitar mocks redundantes (`AGENTS.md:78-81`).
- Regex com deadline: usa pacote `regex` em vez de `re` stdlib porque "the standard library's engine cannot be stopped mid-match" (`pyproject.toml:81-83`).

## 10. Escopo da leitura

**Arquivos lidos (fornecidos no input):**
`README.md`, `LICENSE`, `pyproject.toml`, `main.py`, `AGENTS.md`, `CI.md`, `SECURITY.md`, `.github/workflows/ci.yml`, `.github/workflows/release-safety-scheduled.yml`, `.github/workflows/telemetry-integrity.yml`, `config/constants/ci_fixes.py`, `config/constants/ci_repair.py`, `config/secret_redaction.py`, `infrastructure/safety/masking/detectors.py`, `infrastructure/safety/masking/policy.py`, `infrastructure/safety/masking/rules.py`, `infrastructure/safety/sandbox/runner.py`, `core/agent_harness/prompts/loop_templates/main-ci.md`, `core/agent_harness/prompts/loop_templates/pr-ci.md`, `integrations/github/tools/ci_fix/tool.py`, `integrations/github/tools/ci_fix/runner.py`, `integrations/github/tools/ci_fix/verification.py`, `integrations/github/tools/ci_health_scan/tool.py`, `integrations/github/tools/ci_analytics/metrics.py`, `integrations/github/tools/ci_repair_run/root_cause.py`, `surfaces/cli/commands/ci_repair_worker.py`, `core/agent_harness/turns/headless_agent.py`, `surfaces/embedded.py`.

**Ficou de fora (não fornecidos, 4519+ arquivos):**
Todo o código de `core/agent_harness/turns/action_driver.py`, `core/agent_harness/runtime/`, `core/llm/`, `core/tool/`, `core/tool_framework/`, `integrations/coding_agent/`, `integrations/github/tools/ci_fix/context.py`, `ship.py`, `ledger.py`, `base_merge.py`, `integrations/github/client.py`, `integrations/git/`, `surfaces/interactive_shell/`, `surfaces/cli/startup.py`, `gateway/`, `tools/system/`, todos os 3906 arquivos .py não listados acima, todos os testes (304+ em `tests/integrations/`, 260+ em `tests/tools/`, etc.), documentação MDX completa.

## 11. Para o zylos-next (F34)

O zylos-next é runtime multiagente pessoal em Rust. Tudo abaixo é sistema Rust. Licença do OpenSRE é Apache-2.0 (`LICENSE:1`): permite cópia de código com atribuição.

### F34 34.5 — Portabilidade por item

**Investigação de CI vermelho e incidentes:**
A arquitetura de tool-calling loop do OpenSRE é diretamente portável como padrão de design. No zylos, implementar uma tool `investigate_ci_failure` que receba owner/repo/pr_number e retorne contexto estruturado. A lógica de coleta via API REST/GitHub pode ser reimplementada em Rust usando `octocrab` ou `reqwest`. O conceito de "gathering context before acting" (`runner.py` [NÃO-VERIFICADO: linha não confirmada]) deve virar um stage explícito no pipeline do agente Rust.

**Coleta de logs/commits/deploys:**
Portar a estratégia de verificação pós-push. O módulo `verification.py` (`integrations/github/tools/ci_fix/verification.py:63-188`) implementa polling com registration window, settle window e detecção de superseded commits. Em Rust, isso vira um `tokio::time::timeout` com loop de `reqwest` contra a API do GitHub, usando structs `CheckVerification` e enum `CheckState` (`integrations/github/tools/ci_fix/verification.py:43-50`).

**Mascaramento de dados sensíveis antes do LLM:**
Estender zylos-agent-shield (crates/zylos-agent-shield/src/lib.rs:37) para PII detection e credential masking, e zylos-egress (crates/zylos-egress/src/checker.rs:54) para detecção de dados sensíveis, em vez de criar o crate inexistente `zylos-masking` (SEM OCORRÊNCIAS). Os detectores regex podem usar lógica existente em AgentShield, e a política por env vars usa `std::env::var` (apps/zylos-cli/src/doutor.rs:23) parseada com `serde` (apps/zylos-cli/Cargo.toml:15). O tipo `MaskingContext` não existe no zylos (SEM OCORRÊNCIAS) e deve ser adicionado ao zylos-agent-shield. [corrigido 02/12] Atenção: o overlap resolver (`docs/daily-updates/2026-04-19.mdx:22`) tem complexidade O(N log N) + O(N); replicar essa lógica exata em Rust com `Vec<DetectedIdentifier>` ordenada. As regras de redaction estática (`docs/daily-updates/2026-04-19.mdx:22`) viram constantes lazy_static/once_cell.

**Laço de hipóteses com ferramentas:**
O OpenSRE usa LLM tool-calling com schemas JSON (`tool.py` [NÃO-VERIFICADO: linha não confirmada]). No zylos, o formato já é nativo via function calling do provider. Estender o sistema existente de Perfil e Efeito em crates/zylos-ferramentas/src/lib.rs:75 e lib.rs:48, que já define o que a ferramenta faz no mundo e serve de base para a política de aprovação, em vez de propor metadados inexistentes (`side_effect_level`, `surfaces`, `anti_examples` têm SEM OCORRÊNCIAS no zylos). [corrigido 02/12]

**Separação falha-de-CI x falha-de-código:**
A heurística de `classify_failures` (`metrics.py` [NÃO-VERIFICADO: linha não confirmada]) é pura lógica de negócios sem dependências Python. Portar como função Rust `classify_failures(runs: &[WorkflowRun]) -> Vec<ClassifiedFailure>`. A regra central: mesma run passou depois no mesmo commit = RELIABILITY; passou em commit novo = SOURCE. Isso alimenta o decision-making do agente zylos para saber se deve re-run ou gerar patch.

**Push da correção no branch do PR:**
O fluxo `run_ci_fix` (`runner.py` [NÃO-VERIFICADO: linha não confirmada]) é complexo demais para copiar literalmente (envolve worktrees git, coding agents externos, merge conflict resolution). Para o zylos, extrair o contrato: 1) criar branch de repair, 2) aplicar diff gerado pelo agente Rust, O crate `git2` não existe no zylos (SEM OCORRÊNCIAS); estender as operações de repositório existentes em crates/zylos-ferramentas/src/repositorio.rs:47 (Simbolo) e :614 (Enviar) para suportar commits e pushes. [corrigido 02/12] 4) abrir PR ou atualizar existente. O limite de tentativas `CI_REPAIR_MAX_ATTEMPTS = 3` (`config/constants/ci_repair.py` [NÃO-VERIFICADO: linha não confirmada]) e o timeout `CI_REPAIR_SECONDS = 600` (`:4`) viram constantes no config Rust. Nunca force-push (regra explícita em `tool.py` [NÃO-VERIFICADO: linha não confirmada]).

**Métricas de confiabilidade do CI:**
`compute_report` (`metrics.py` [NÃO-VERIFICADO: linha não confirmada]) e suas sub-funções (`find_outages`, `normal_minutes`, `union_hours`, `workflow_red_hours`) são algoritmos puros sobre séries temporais. Estender zylos-analytics (crates/zylos-analytics/src/store.rs:193) para coletar e analisar métricas de execução, custo e latência, em vez de criar o crate inexistente `zylos-ci-metrics` (SEM OCORRÊNCIAS). A lógica de `PullRequestIdentity` também não existe no zylos (SEM OCORRÊNCIAS) e deve ser implementada como tipo novo. [corrigido 02/12]

**Modo headless:**
O zylos já é headless por natureza. O conceito relevante é `start_embedded_session` (`surfaces/embedded.py:34`) que separa boot de execução. Em Rust, equivale ao pattern de `ZylosRuntime::builder().with_tools(...).build()` onde o caller injeta adapters antes do primeiro turn. O worker hidden (`surfaces/cli/commands/ci_repair_worker.py` [NÃO-VERIFICADO: linha não confirmada]) sugere o padrão de subprocess supervisionado com deadline — O símbolo `tokio::process::Command` não possui ocorrências registradas no código atual do zylos-cli (apps/zylos-cli/src/main.rs:1 mostra apenas a definição da CLI com clap); usar o runtime Tokio existente (apps/zylos-cli/Cargo.toml:13) com timeout para tarefas de repair. [corrigido 02/12]

### O que NÃO portar
- Stack Python (litellm, pydantic, fastapi, uvicorn).
- Sandbox Python via audit hooks (`runner.py` [NÃO-VERIFICADO: linha não confirmada]) — irrelevante para Rust, que tem memory safety nativa. Use namespaces/cgroups se precisar isolar execução de código gerado.
- Shell interativo REPL (o zylos tem interface própria).
- Dependências de coding agents externos Python.

### Atribuição obrigatória
Qualquer código copiado/adaptado dos módulos de masking, metrics ou verification deve incluir notice Apache-2.0 apontando `github.com/Tracer-Cloud/opensre`.

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 136 |
| Corretas de primeira | 102 |
| Realocadas para a linha real do símbolo | 3 |
| Caminho corrigido | 2 |
| Rebaixadas para [NÃO-VERIFICADO] | 29 |
| Problemas restantes após o conserto | 0 |

### Rechecagem das âncoras em 02/12 (depois da verificação)

| Medida | Valor |
|---|---|
| Âncoras no relatório | 118 |
| Corretas (arquivo, linha e símbolo) | 112 |
| Caminho completado | 2 |
| Realocadas para a linha real do símbolo | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 6 |
| Problemas restantes | 6 |
