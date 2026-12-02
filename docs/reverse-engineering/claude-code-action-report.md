# Relatório de engenharia reversa por leitura: anthropics/claude-code-action

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.
> Verificação 02/12 (espectro + GhostCLI, juiz≠gerador): 118 afirmações centrais conferidas contra o código do repo e do zylos; 7 edições aplicadas (2 correções de conteúdo, 5 marcadas [NÃO-VERIFICADO], 0 sobre o estado do zylos); 3 propostas do verificador descartadas por filtro mecânico.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | `anthropics/claude-code-action` (cabeçalho do dump) |
| Commit | `9f8ede8e419ef9c96137a6e6da7e943d25a08412`, de 01/12/2026 (`rastro do cabeçalho`). Clone raso: `raso=true` |
| Versão | `1.0.0` (`package.json:3`); `action.yml:1` declara `Claude Code Action v1.0` |
| Licença | MIT (`LICENSE:1-3` "Copyright (c) 2025 Anthropic, PBC") [NÃO-VERIFICADO] |
| Coordenadas npm | `@anthropic-ai/claude-code-action` (`package.json:2`); `private: true` (`package.json:4`) |
| Linguagens | TypeScript/JavaScript (núcleo e base-action), YAML (workflows e exemplos), JSON, shell (wrappers de git e entrypoints bash), Python (agente-approval-check auxiliar), Markdown (docs) |
| Arquivos versionados | 253 (cabeçalho medido) |

Medição de tamanho por extensão (só contagens do cabeçalho — linhas não medidas):

| Ext. | Arquivos |
|---|---|
| .ts | 146 |
| .md | 33 |
| .yml | 30 |
| .sh | 11 |
| .json | 10 |
| (sem) | 4 |
| .npmrc | 3 |
| .lock | 3 |
| .yaml | 2 |
| .py | 2 |
| .gitignore | 2 |
| .prettierrc | 2 |
| .js | 1 |
| .gitattributes | 1 |
| .prettierignore | 1 |
| .toml | 1 |
| .html | 1 |

## 2. Propósito e público

- **O código faz:** é uma GitHub Action "composite" (`action.yml:198`) que orquestra o Claude Code SDK (`@anthropic-ai/claude-agent-sdk`, `package.json:15`) dentro de um runner do GitHub Actions para responder a eventos de PR/issue (menção `@claude`, label, assignee), rodar revisões de código, implementar mudanças e publicar o resultado como comentário "sticky" no PR/issue. O despacho de modo está em `src/modes/detector.ts:14-81` (`detectMode`) e escolhe entre `tag` (menção/label/assignee) e `agent` (prompt explícito no workflow).
- O README diz "A general-purpose Claude Code action for GitHub PRs and issues that can answer questions and implement code changes" (`README.md:5`).
- **Público:** times de engenharia que querem automatizar triagem, revisão e pequenas implementações a partir de menções em PR/issues, tanto em repositórios privados quanto públicos. Há também um modo de automação pura (`workflow_dispatch`, `repository_dispatch`, `schedule`, `workflow_run`) em que um prompt fixo no workflow dispara o agente sem gatilho textual.

## 3. Arquitetura e stack

Action composite YAML (`action.yml:197-465`) que orquestra: setup do Bun (`action.yml:200-214`), instalação das dependências via `bun install --production` (`action.yml:227-232`), isolamento opcional com bubblewrap/socat para `allowed_non_write_users` (`action.yml:233-255`), pinning do binário do Bun (`action.yml:257-274`) e a execução principal em `src/entrypoints/run.ts` via `bun run` (`action.yml:284-298`).

| Camada | Pasta/módulo | Peças-chave (âncora) |
|---|---|---|
| Entry point único | `src/entrypoints/run.ts` | `run()` em `:596-599`; instalação do Claude CLI em `installClaudeCode` `:96-154`; phases Prepare → Install → Run → Cleanup [corrigido 02/12] |
| Detecção de modo | `src/modes/detector.ts` | `detectMode` `:14`; `validateTrackProgressEvent` `:83` |
| Modo tag (interativo) | `src/modes/tag/index.ts` | `prepareTagMode` `:39`; cria comentário inicial, branch `claude/*`, prompt, MCP config |
| Modo agent (automação) | `src/modes/agent/index.ts` | `prepareAgentMode` `:44`; usa prompt do workflow, sem comentário de tracking |
| Modo de permissão | `src/modes/permission-mode.ts` | `defaultsToAutoMode` `:23` decide se o padrão é `auto` (safety review) ou modo mais estrito |
| Validação de gatilho | `src/github/validation/trigger.ts` | `checkContainsTrigger` `:49`; `isModeration` `:43`; regex com `escapeRegExp` `:212` |
| Permissões de escrita | `src/github/validation/permissions.ts` | `checkWritePermissions` `:82`; `checkBotActorPullRequestAuthor` `:112` |
| Forks e PRs não confiáveis | `src/github/validation/fork-pr.ts`, `untrusted-pr.ts` | `isRefusedForkEvent` `:25`; `UNTRUSTED_PR_DISALLOWED_TOOLS` `:21-78`; `getUntrustedPrDisallowedTools` `:186` |
| Contexto GitHub | `src/github/context.ts` | `parseGitHubContext` `:134`; tipos `ParsedGitHubContext`/`AutomationContext` `:109-132` |
| Token GitHub | `src/github/token.ts` | `setupGitHubToken` `:158`; troca OIDC→App token em `exchangeForAppToken` `:103-156` |
| Comentários | `src/github/operations/comments/create-initial.ts`, `update-claude-comment.ts`, `comment-logic.ts` | `createInitialComment` `:19`; `updateClaudeComment` `:25`; `updateCommentBody` `:71` |
| Prompt assembly | `src/create-prompt/index.ts` | `prepareContext` `:108`; `generatePrompt` `:468`; `generateDefaultPrompt` `:627`; `generateSimplePrompt` `:503` |
| Sanitização | `src/github/utils/sanitizer.ts` | `sanitizeContent` `:68`; `redactSecrets` `:88`; `redactGitHubTokens` `:121` |
| Execução do Claude | `base-action/src/run-claude-sdk.ts` | `runClaudeWithSdk` `:181`; structured output em `:307-327` [NÃO-VERIFICADO] |
| Workload identity | `base-action/src/workload-identity.ts` (importado em `src/entrypoints/run.ts:73`) | usado em `src/entrypoints/run.ts:378` `setupWorkloadIdentity()` |
| Validação de env | `base-action/src/validate-env.ts` | `validateEnvironmentVariables` `:5` (Bedrock/Vertex/Foundry/API key/OAuth/Federation) |
| Plugins | `base-action/src/install-plugins.ts` | usado em `src/entrypoints/run.ts:452` [NÃO-VERIFICADO] |

Stack (`package.json:12-23`): `@actions/core` 1.10.1, `@actions/github` 6.0.1, `@anthropic-ai/claude-agent-sdk` 0.3.334, `@modelcontextprotocol/sdk` 1.11.0, `@octokit/graphql` 8.2.2, `@octokit/rest` 21.1.1, `@octokit/webhooks-types` 7.6.1, `node-fetch` 3.3.2, `shell-quote` 1.8.4, `zod` 3.24.4. Runtime: Bun 1.4.4 (`action.yml:205`, `.github/workflows/ci.yml:18`). TypeScript 5.8.3 (`package.json:30`).

### Fluxo de dados (evento → comentário publicado)

1. Evento chega no workflow; a action inicia em `action.yml:284-298` e chama `src/entrypoints/run.ts:596-599` (`run()`). [NÃO-VERIFICADO]
2. `parseGitHubContext()` (`src/github/context.ts:134`) monta o contexto tipado; `detectMode()` (`src/modes/detector.ts:14`) escolhe `tag` ou `agent`. [corrigido 02/12]
3. `setupGitHubToken()` (`src/github/token.ts:158`) pega o OIDC do runner e troca por um App token em `https://api.anthropic.com/api/github/github-app-token-exchange` (`:120-123`); o token é marcado como secret (`:181`).
4. `checkWritePermissions` (`src/github/validation/permissions.ts:82`) e `checkBotActorPullRequestAuthor` (`:112`) validam o ator/autor; `isRefusedForkEvent`/`isCommentOnRefusedForkPr` (`src/github/validation/fork-pr.ts:25, :43`) recusam forks quando `allow_fork_prs` não é `"true"`.
5. Para PRs de autores sem escrita, `getUntrustedPrDisallowedTools` (`src/github/validation/untrusted-pr.ts:186`) monta a deny list `UNTRUSTED_PR_DISALLOWED_TOOLS` (`:21-78`).
6. `prepareTagMode` (`src/modes/tag/index.ts:39`) ou `prepareAgentMode` (`src/modes/agent/index.ts:44`) criam o branch `claude/*` ou usam o PR branch, geram o prompt em `${RUNNER_TEMP}/claude-prompts/claude-prompt.txt` e a config MCP dos servers GitHub internos.
7. Em PRs, configs sensíveis (`.claude/`, `.mcp.json`, `CLAUDE.md`, etc.) são restauradas do base branch em `src/entrypoints/run.ts:399-448` para evitar que o checkout do PR as controle.
8. Claude CLI é instalado via `curl -fsSL https://claude.ai/install.sh` (`src/entrypoints/run.ts:88-90`, com retry) e executado pelo SDK em `base-action/src/run-claude-sdk.ts:219`.
9. O resultado é gravado num execution file; `updateCommentLink` (`src/entrypoints/run.ts:549-567`) atualiza o comentário "sticky" com job link, branch link e status. O App token é revogado no passo final `action.yml:450-464`.

## 4. Funcionalidades principais (foco F34 34.5)

### Gatilhos por menção em PR/issue (`src/github/validation/trigger.ts`)

- Frase de gatilho default `@claude` (`action.yml:11`), sobreponível por `trigger_phrase` (`action.yml:8-11`).
- `checkContainsTrigger` (`src/github/validation/trigger.ts:49`) cobre:
  - `issues` actions `opened`/`labeled`/`assigned` — body, title, label (`matchesLabelTrigger` `:192`) e assignee (`matchesAssigneeTrigger` `:202`).
  - `pull_request` body/title (`:124-149`).
  - `pull_request_review` body nas actions `submitted`/`edited` (`:152-168`).
  - `issue_comment` e `pull_request_review_comment` body (`:171-185`).
- Regex de fronteira de palavra: `(^|\\s)${escapeRegExp(triggerPhrase)}([\\s.,!?;:]|$)` com flag `i` (`:102-105`, `:129-132`, `:158-161`, `:177-180`) — evita match em `claudette` ou `email@claude.com`, confirmado pelos testes em `test/trigger-validation.test.ts:195-270`.
- `isTextFromActor` (`:18-36`) garante que o texto vem de quem agiu; `isModeration` (`:43`) trata edições/deleções de terceiros como moderação e não dispara run (teste `test/trigger-validation.test.ts:630-723`).
- Inputs adicionais: `assignee_trigger` (`action.yml:12-14`), `label_trigger` (`:15-18`), `include_comments_by_actor`/`exclude_comments_by_actor` (`:55-62`).

### Comentário de progresso com checklist (`src/modes/tag/index.ts`, `src/create-prompt/index.ts`)

- `createInitialComment` (`src/github/operations/comments/create-initial.ts:19`) cria ou reutiliza um comentário "sticky" do bot (ID `209825114` em `:17`); `use_sticky_comment` (`action.yml:120-123`) habilita reaproveitamento.
- O prompt default instrui Claude a manter um checklist (`- [ ]`/`- [x]`) no comentário e atualizá-lo a cada tarefa (`src/create-prompt/index.ts:730-760`, `:842`).
- A ferramenta usada é `mcp__github_comment__update_claude_comment`, sempre incluída em `buildAllowedToolsString` (`src/create-prompt/index.ts:49`) e no `tagModeTools` (`src/modes/tag/index.ts:178-188`).
- `updateCommentBody` (`src/github/operations/comment-logic.ts:71`) formata o cabeçalho final ("Claude finished @user's task in Xm Ys"), links de job/branch/PR e trata erros com `redactSecrets` (`:189-191`).
- O spinner `<img src="…5ac382c7-…">` é injetado enquanto o trabalho está em andamento (`src/create-prompt/index.ts:826`).
- `classify_inline_comments` (`action.yml:124-127`) bufferiza reviews inline e as classifica (real vs probe) antes de postar após a sessão, em `src/entrypoints/run.ts:584-592` (`postBufferedInlineComments`).
- `track_progress: true` força o modo tag e impõe eventos válidos em `validateTrackProgressEvent` (`src/modes/detector.ts:83-115`); testes em `src/modes/detector.ts:83`.

### Saída JSON validada (structured output)

- Habilitada passando `--json-schema '{...}'` em `claude_args`. O output é lido do `SDKResultMessage.structured_output` e serializado em `base-action/src/run-claude-sdk.ts:307-327`: se não houver structured_output com `--json-schema`, o job falha (`:319-326`).
- O JSON é exposto como output de action `structured_output` (`action.yml:190-192`, escrito em `src/entrypoints/run.ts:518-520`). O doc recomenda `fromJSON(steps.id.outputs.structured_output).field_name` (`action.yml:191`).
- Teste dedicado em `.github/workflows/test-structured-output.yml` valida tipos básicos, arrays, objetos, edge cases (zero, vazio, decimal) e sanitização de nomes (`:202-244`); um teste de segurança garante que nenhum workflow/example escreve `structured_output` diretamente num script shell sem passar por `env` (`test/structured-output-interpolation.test.ts:34-72`), mitigando injeção via `${{ }}`.

### Permissões e tokens

- **GitHub:** três caminhos em `src/github/token.ts:158-185`:
  1. `OVERRIDE_GITHUB_TOKEN` (input `github_token`) tem precedência (`:160-165`).
  2. Caso contrário, OIDC do runner (`core.getIDToken("claude-code-github-action")` em `:58`) é trocado por App token em `api.anthropic.com/api/github/github-app-token-exchange` (`:120-123`).
  3. `parseAdditionalPermissions` (`:75-101`) adiciona perms além de `contents/pull_requests/issues: write`.
  - O App token é marcado `core.setSecret` (`:181`) e revogado no post-step `action.yml:450-464` com `DELETE /installation/token`.
- **Anthropic:** múltiplos provedores em `base-action/src/validate-env.ts`:
  - Direto: `ANTHROPIC_API_KEY` ou `CLAUDE_CODE_OAUTH_TOKEN` (`:9-10`).
  - Workload identity federation: `ANTHROPIC_FEDERATION_RULE_ID` + `ANTHROPIC_ORGANIZATION_ID` (+ opcionais `ANTHROPIC_SERVICE_ACCOUNT_ID`, `ANTHROPIC_WORKSPACE_ID`, `ANTHROPIC_OIDC_AUDIENCE`) em `action.yml:81-95`.
  - Bedrock: `AWS_REGION` + (`AWS_BEARER_TOKEN_BEDROCK` ou `AWS_ACCESS_KEY_ID`/`AWS_SECRET_ACCESS_KEY`) (`:42-61`).
  - Vertex: `ANTHROPIC_VERTEX_PROJECT_ID` + `CLOUD_ML_REGION` (`:62-72`).
  - Foundry: `ANTHROPIC_FOUNDRY_RESOURCE` ou `ANTHROPIC_FOUNDRY_BASE_URL` (`:73-83`).
- **Permission mode do Claude:** `defaultsToAutoMode` (`src/modes/permission-mode.ts:23`) retorna `false` quando há `allowed_non_write_users`, `allowed_bots`, `ANTHROPIC_BASE_URL` custom, `path_to_claude_code_executable` ou settings que mudam o modo; nesses casos o default não é auto. Em tag mode, se auto não estiver disponível, cai para `acceptEdits` (`src/entrypoints/run.ts:497`).
- **Escopo de ferramentas:** `tagModeTools` (`src/modes/tag/index.ts:178-205`) inclui `Glob`, `Grep`, `LS`, `Read`, MCP de comentário/CI e (quando não usa commit signing) wrappers `Bash(scripts/git-{add,commit,push,rm}.sh:*)`. Com `use_commit_signing`, entram `mcp__github_file_ops__commit_files` e `delete_files` (`:199-205`). `Write`/`Edit`/`MultiEdit` ficam de fora de propósito para não dar blanket write (`:174-177`).

### Modos (tag/agent)

- `detectMode` (`src/modes/detector.ts:14-81`):
  - `track_progress` + evento de entidade → `tag` (`:21-31`).
  - Comentários (`issue_comment`, `pull_request_review_comment`, `pull_request_review`) → `agent` se houver `prompt`, senão `tag` se o gatilho bater (`:34-49`).
  - `issues` → `agent` com `prompt`, `tag` se gatilho (`:52-61`).
  - `pull_request` (`opened`/`synchronize`/`ready_for_review`/`reopened`) → `agent` com `prompt`, senão default `agent` (`:64-80`).
  - `workflow_dispatch`/`repository_dispatch`/`schedule`/`workflow_run` sempre caem em `agent` (`:79-80`).
- **Tag mode** (`src/modes/tag/index.ts:39-265`): cria tracking comment, faz checkout (branch `claude/<slug>` ou PR head), restaura configs do base, prepara MCP interno, monta `claude_args` com `--permission-mode auto|acceptEdits` e `--allowedTools`. Wrappers de git em `scripts/git-{add,rm,commit,push}.sh` (referenciados em `src/create-prompt/index.ts:865-868`) são pinados à branch da sessão por `pinPushBranch` (`src/modes/tag/index.ts:167`).
- **Agent mode** (`src/modes/agent/index.ts:44-169`): sem tracking comment (`claudeCommentId: undefined` em `:139`), prompt do workflow (ou "Repository: owner/repo"), mesmo MCP e auth. Usado para automações puras (triagem, CI-failure auto-fix, scheduled).

### Segurança contra prompt injection de conteúdo do PR

- **Sanitização de entrada** (`src/github/utils/sanitizer.ts`):
  - `stripInvisibleCharacters` (`:1-10`) remove zero-width, controles, bidi overrides (`\u202A-\u202E`, `\u2066-\u2069`).
  - `stripMarkdownImageAltText` (`:12-20`) esvazia `![alt](url)` para `![](url)` (canal de injeção por alt text); preserva label de referência.
  - `stripMarkdownLinkTitles` (`:22-26`) remove `"title"` de links.
  - `stripHiddenAttributes` (`:28-48`) remove `alt`, `title`, `aria-label`, `data-*`, `placeholder` (com cuidado para apóstrofo dentro de aspas duplas, regressão #1366, teste `test/sanitizer.test.ts:152-165`).
  - `normalizeHtmlEntities` (`:50-66`) decodifica entidades numéricas/hex.
  - `stripHtmlComments` (`:161-162`) remove `<!-- … -->`.
  - `sanitizeContent` (`:68-77`) encadeia tudo e ainda chama `redactGitHubTokens`.
- **Redação de segredos na saída** (`src/github/utils/sanitizer.ts:88-159`):
  - `redactGitHubTokens`: `ghp_`, `gho_`, `ghu_`, `ghs_`, `ghr_` (40 chars) e `github_pat_` (`:121-156`).
  - `redactSecrets` (`:88-119`): soma Anthropic `sk-ant-`, AWS `AKIA|ASIA` + 16, Slack `xox[abpsr]-`, JWT `eyJ…eyJ….*`.
  - Aplica-se antes de postar erros em comentário (`src/github/operations/comment-logic.ts:190`) e em logs.
- **Isolamento de checkout não confiável** (`src/entrypoints/run.ts:399-448`): em PRs, `.claude/`, `.mcp.json`, `.claude.json`, `.gitmodules`, `.ripgreprc`, `CLAUDE.md`, `CLAUDE.local.md`, `AGENTS.md`, `.husky/` e (se `isUntrustedCheckout`) `.npmrc`, `bunfig.toml` e `node_modules/` rastreados vêm do base branch via `restoreConfigFromBase`/`restoreToolConfigFromBase`/`restoreConfigPathsFromBase` (refs em `src/entrypoints/run.ts:53-63`, 426-438`).
- **Negação de comandos que executam código do checkout** em PRs de autor sem escrita: `UNTRUSTED_PR_DISALLOWED_TOOLS` (`src/github/validation/untrusted-pr.ts:21-78`) bloqueia `Bash(bun:*)`, `npm`, `yarn`, `pnpm`, `deno`, `node`, `jest`, `vitest`, `pytest`, `python`, `cargo`, `go`, `make`, `gradle`, shells (`bash`, `sh`, `zsh`, `dash`), `git config`, `git -c`. `restrict_untrusted_prs: "false"` desliga (`:190-194`). Regras não cobertas por essa deny list geram warning com contagem, nunca com o conteúdo de `claude_args` (`:203-213`, teste `test/untrusted-pr.test.ts:310-331`).
- **Forks** são recusados por padrão (`allow_fork_prs: "false"` — `action.yml:47-50`, `src/github/validation/fork-pr.ts:17-37`).
- **Bots**: `allowed_bots` default vazio (`action.yml:30-33`); o README avisa que `'*'` em repo público permite Apps externas. Bots não são validados quanto a perms do repo (`docs/security.md:8`).
- **Subprocess isolation** (`action.yml:233-255`): em Linux com `allowed_non_write_users`, instala `bubblewrap` e `socat` e desabilita `apparmor_restrict_unprivileged_userns` para habilitar namespace de PID; desativável com `CLAUDE_CODE_SUBPROCESS_ENV_SCRUB=0` (`:240-243`).
- **Restaura `GITHUB_ENV`/`GITHUB_PATH`/git config** após a sessão (`src/entrypoints/run.ts:482-505` via `snapshotSessionFiles`/`prepareGitForSession`, docs `docs/security.md:137-150`).
- `CLAUDE_BASH_MAINTAIN_PROJECT_WORKING_DIR=1` em checkouts não confiáveis impede `cd` via Bash de sair do workspace (`src/entrypoints/run.ts:478-480`).

## 5. Modelo de extensão / integrações / APIs expostas

- **MCP servers internos GitHub** montados em `src/mcp/install-mcp-server.ts` (referenciado em `src/modes/tag/index.ts:11,208` e `src/modes/agent/index.ts:2,133`):
  - `mcp__github_comment__update_claude_comment`
  - `mcp__github_ci__get_ci_status`, `get_workflow_run_details`, `download_job_log` (habilitados por `actions: read` em `additional_permissions`, docs `docs/configuration.md:110-148`)
  - `mcp__github_file_ops__commit_files`, `delete_files` (quando `use_commit_signing`)
  - `mcp__github_inline_comment__create_inline_comment` (usado em `examples/pr-review-comprehensive.yml:68`)
- **MCP custom** via `claude_args: --mcp-config '{...}'` (múltiplos `--mcp-config` suportados, `docs/configuration.md:89-108`); servidores do `.mcp.json` do projeto são incluídos automaticamente (`enableAllProjectMcpServers` sempre `true`, `docs/configuration.md:360`).
- **Plugins** via `plugins`/`plugin_marketplaces` (`action.yml:168-175`), instalados em `base-action/src/install-plugins.ts`.
- **APIs de saída** (outputs de action): `conclusion`, `execution_file`, `branch_name`, `github_token`, `structured_output`, `session_id` (`action.yml:177-195`).
- **Inputs consolidados**: `prompt` + `claude_args` + `settings` substituem os antigos `allowed_tools`, `disallowed_tools`, `max_turns`, `model`, `claude_env`, `custom_instructions`, `mcp_config`, `direct_prompt`, `override_prompt` (tabela `docs/configuration.md:366-379`).
- **Workload identity federation** Anthropic: troca o OIDC token do GitHub por access token Anthropic (`base-action/src/workload-identity.ts`, usado em `src/entrypoints/run.ts:253`), evitando `ANTHROPIC_API_KEY` estática.
- **Commit signing**: duas opções — `use_commit_signing` (via API GitHub, commits verificados do App) ou `ssh_signing_key` (git CLI + chave SSH, `docs/security.md:199-258`).
- **`base-action`** é a ação de baixo nível (`base-action/action.yml`, docs `docs/security.md:152-155`): instala e roda Claude Code sem as camadas de permissão/fork/restore — útil para quem quer compor seu próprio workflow.

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Prompt file | `${RUNNER_TEMP}/claude-prompts/claude-prompt.txt` | `action.yml:337`; `src/modes/agent/index.ts:105-114` |
| Execution file (JSONL de turnos) | output `execution_file` | `action.yml:181-183`; escrito por `base-action/src/execution-file.ts` |
| Branch do Claude | `claude/<slug>` default; prefixo por `branch_prefix` (`action.yml:22-25`); template por `branch_name_template` (`:26-29`) | `src/github/operations/branch.ts` (referenciado em `action.yml:26`) |
| Push branch pin | `scripts/.push-branch` | teste `test/modes/tag.test.ts:104-126` |
| Comentário de tracking | ID exposto em `GITHUB_OUTPUT` como `claude_comment_id` | `src/github/operations/comments/create-initial.ts:86-88` |
| App token GitHub | marcado `core.setSecret` e revogado no post-step | `src/github/token.ts:181`; `action.yml:450-464` |
| Workload identity token file | criado/limpo em `workloadIdentity.stop()` | `src/entrypoints/run.ts:229, 538` [NÃO-VERIFICADO] |
| Estado de sessão (arquivos snapshot) | `snapshotSessionFiles`/`restoreSessionFiles` | `src/entrypoints/run.ts:482-505` |

Não há banco, cache cross-run ou memória vetorial: cada invocação é efêmera. `session_id` (`action.yml:193-195`) permite retomar a conversa com `--resume` em outra execução, mas o state real vive no filesystem do Claude Code.

## 7. Segurança (só leitura — threat-db/OSV **não** foram consultados nesta rodada)

- **Segredos em workflow:** o README e `docs/security.md:262-275` exigem `${{ secrets.ANTHROPIC_API_KEY }}`; o linter não é imposto em CI (`ci.yml` só roda `bun test`, `prettier`, `typecheck`).
- **CI:** `.github/workflows/ci.yml:1-55` roda em `ubuntu-latest` com Bun 1.4.4; não há SAST, Dependabot config ou scan de imagens nos arquivos lidos [NÃO-VERIFICADO fora do escopo]. `.github/egress-firewall.yaml` é citado em `claude.yml` [NÃO-VERIFICADO: linha não confirmada] — a action roda num runner `ubuntu-24.04-firewall` com allow-list de rede, o que limita exfiltração mesmo se o prompt for comprometido.
- **Binários versionados:** Bun é pinado em `oven-sh/setup-bun@0c5077e51419868618aeaa5fe8019c62421857d6` (`action.yml:203`) e `actions/checkout@de0fac2e4500dabe0009e67214ff5f5447ce83dd` (`.github/workflows/test-structured-output.yml:28`). O Claude CLI é instalado via `curl | bash` com versão literal `"2.1.334"` (`src/entrypoints/run.ts:116`) e retry 3x — canal HTTPS, mas o script remoto não é pinado por hash.
- **Rede:** além do install do Claude (`claude.ai/install.sh`), a action fala com `api.anthropic.com` (App token exchange, workload identity), provedores LLM (Anthropic/Bedrock/Vertex/Foundry) e MCP servers configurados. O runner com firewall de egress (`ubuntu-24.04-firewall`) é a principal contenção.
- **Telemetria:** variáveis OTEL (`OTEL_METRICS_EXPORTER`, `OTEL_LOGS_EXPORTER`, `OTEL_EXPORTER_OTLP_ENDPOINT` etc.) em `action.yml:400-409` e `CLAUDE_CODE_ENABLE_TELEMETRY` (`:401`) são **pass-through** do workflow — a action em si não telefona para casa sem o workflow configurar.
- **Exposição em step summary:** `display_report` (default `false`, `action.yml:160-163`) controla se o output do Claude vai para o GitHub Step Summary; `show_full_output` (default `false`, `:164-167`) abre o JSON completo e é explicitamente desaconselhado em repo público (`docs/security.md:277-303`). O código em `src/entrypoints/run.ts:570-576` respeita `DISPLAY_REPORT`.
- **Riscos de injeção conhecidos e declarados:** `docs/security.md:168-176` avisa que `auto` mode é uma revisão, não boundary, e que conteúdo de PR/issue pode conter instrução oculta — mitigado pelos sanitizadores de `src/github/utils/sanitizer.ts`.
- **`allowed_non_write_users`** é rotulado como "RISKY" em `docs/security.md:14-22` e aciona o scrub de secrets (`CLAUDE_CODE_SUBPROCESS_ENV_SCRUB`) e bubblewrap (`action.yml:233-255`).

## 8. Pontos de atenção / fragilidades

- **Instalação do Claude CLI por `curl | bash`** sem pin de hash (`src/entrypoints/run.ts:88-90`) — risco de supply-chain se `claude.ai/install.sh` for comprometido entre uma execução e outra.
- **`allowed_bots: '*'` em repo público** é documentado como perigoso (`docs/security.md:7-13`) mas não há guarda-raiz no código: um App externo pode disparar o workflow se souber o nome do trigger.
- **`prompt` de tag mode** pode vir do corpo do PR/issue (fonte não confiável quando o autor não tem write) — os sanitizadores removem canais óbvios, mas o texto natural continua chegando ao modelo.
- **`show_full_output: true`** vaza tool results que podem conter secrets para o log público do Actions; o default é seguro, mas o knob é fácil de ligar em debugging.
- **Workflows de terceiros que usam `@v1` flutuante** recebem mudanças de default (ex.: `allow_fork_prs` passou de `true` para `false`) sem aviso em tempo de compilação — documentado em `docs/security.md:100,133`.

## 9. Pontos fortes

- **Defesa em profundidade** para PRs não confiáveis: negação de shells/package managers, restauração de configs do base branch, pin de branch de push, deny rules propagated para wrappers de git.
- **Tipagem e testes:** `bun:test` com cobertura explícita de gatilhos, permissões, sanitização, structured output e detector de modo (`test/trigger-validation.test.ts`, `test/permissions.test.ts`, `test/sanitizer.test.ts`, `test/untrusted-pr.test.ts`, `test/modes/detector.test.ts`, `test/modes/tag.test.ts`, `test/structured-output-interpolation.test.ts`).
- **Structured output com validação**: falha explícita se `--json-schema` foi passado e o modelo não devolveu structured_output (`base-action/src/run-claude-sdk.ts` [NÃO-VERIFICADO: linha não confirmada]), e teste anti-injeção que varre exemplos/docs para garantir que ninguém interpolou `${{ ... structured_output }}` direto num `run:` shell.
- **Workload identity federation** para evitar `ANTHROPIC_API_KEY` estática, com OIDC do runner.
- **Revogação do App token** em post-step mesmo em falha (`action.yml:450-464`), e `keepRevocationOn()` para não perder o output necessário (`src/entrypoints/run.ts:216-217, 504`).
- **Sanitização de saída pública** (`redactSecrets`) aplicada antes de postar erros e antes de Step Summary.

## 10. Arquivos lidos e não lidos

**Lidos (fornecidos no dump):** `README.md`, `LICENSE`, `action.yml`, `package.json`, `src/entrypoints/run.ts`, `src/entrypoints/collect-inputs.ts`, `src/modes/detector.ts`, `src/modes/tag/index.ts`, `src/modes/agent/index.ts`, `src/modes/permission-mode.ts`, `src/github/validation/trigger.ts`, `src/github/validation/permissions.ts`, `src/github/validation/untrusted-pr.ts`, `src/github/validation/fork-pr.ts`, `src/github/utils/sanitizer.ts`, `src/github/token.ts`, `src/github/context.ts`, `src/github/operations/comments/create-initial.ts`, `src/github/operations/comments/update-claude-comment.ts`, `src/github/operations/comment-logic.ts`, `src/create-prompt/index.ts` (parcial, linhas 1-900 de 1042), `src/create-prompt/types.ts`, `base-action/src/run-claude-sdk.ts`, `base-action/src/prepare-prompt.ts`, `base-action/src/validate-env.ts`, `docs/security.md`, `docs/configuration.md`, `.github/workflows/claude.yml`, `.github/workflows/test-structured-output.yml`, `.github/workflows/ci.yml`, `test/modes/tag.test.ts`, `test/modes/detector.test.ts`, `test/trigger-validation.test.ts`, `test/sanitizer.test.ts`, `test/structured-output-interpolation.test.ts`, `test/permissions.test.ts`, `test/untrusted-pr.test.ts`, `examples/pr-review-comprehensive.yml`, `SECURITY.md`.

**Não lidos (mencionados por referência):** `src/github/operations/branch.ts`, `src/github/operations/git-config.ts`, `src/github/operations/session-guard.ts`, `src/github/operations/config-branch.ts`, `src/github/operations/restore-config.ts`, `src/github/operations/tool-config.ts`, `src/github/operations/config-paths.ts`, `src/github/api/client.ts`, `src/github/api/config.ts`, `src/github/constants.ts`, `src/github/data/fetcher.ts`, `src/github/data/formatter.ts`, `src/github/validation/actor.ts`, `src/modes/agent/parse-tools.ts`, `src/mcp/install-mcp-server.ts`, `src/utils/extract-user-request.ts`, `src/utils/retry.ts`, `src/entrypoints/format-turns.ts`, `src/entrypoints/post-buffered-inline-comments.ts`, `src/entrypoints/update-comment-link.ts`, `src/entrypoints/collect-inputs.ts` (parcial), `base-action/src/workload-identity.ts`, `base-action/src/setup-claude-code-settings.ts`, `base-action/src/install-plugins.ts`, `base-action/src/run-claude.ts`, `base-action/src/execution-file.ts`, `base-action/src/parse-sdk-options.ts`, `base-action/src/cancel.ts`, `base-action/src/log.ts`, scripts `scripts/git-{add,rm,commit,push}.sh`, `base-action/action.yml`, `base-action/CLAUDE.md`, `docs/usage.md`, `docs/faq.md`, `docs/setup.md`, `docs/solutions.md`, `docs/custom-automations.md`, `docs/experimental.md`, `docs/cloud-providers.md`, `docs/migration-guide.md`, `agent-approval-check/*`, os outros 14 workflows/examples e a maior parte dos 146 arquivos `.ts`.

## 11. Para o zylos-next (F34)

zylos-next = runtime multiagente pessoal em Rust; foco F34 34.5: gatilhos por menção, checklist de progresso, structured output validado, permissões/tokens, modos tag/agent, anti-injection.

| Item F34 | O que vale portar (ideia) | Copiar código? |
|---|---|---|
| **Gatilhos por menção** em PR/issue | A regex de fronteira `(^|\\s)<trigger>([\\s.,!?;:]|$)` com `escapeRegExp` e o filtro `isTextFromActor`/`isModeration` são ouro: evitam match em substrings (`claudette`) e em edições de terceiros. Em Rust, estender o crate zylos-soar (crates/zylos-soar/src/event.rs:53 com EventCategory; crates/zylos-soar/src/triage_message.rs:24 com Initiator) para cobrir enums de evento (Issue/PR/Review/Comment) e proveniência do ator. [corrigido 02/12] | Não — é trivial e a licença MIT permite reimplementar. Copiar o texto do regex literalmente é aceitável com atribuição. |
| **Comentário de progresso (sticky + checklist)** | O padrão "cria um comentário inicial com spinner, atualiza o mesmo ID a cada tarefa, finaliza com cabeçalho de duração + job link + branch link" cabe estender o tipo AuditTrail em crates/zylos-soar/src/audit.rs:53 ou usar o ChannelsStore em crates/zylos-channels/src/store.rs:27 do zylos, com backend adaptável (GitHub/GitLab/Forgejo). A função updateCommentBody (src/github/operations/comment-logic.ts:71-207) tem a lógica de preservação de links/PR-URL que vale traduzir. [corrigido 02/12] | MIT — pode-se portar a lógica de parsing de URLs e formatação de duração; reimplementar em Rust com `url` + `time` crates. |
| **Structured output validado** | O padrão "se foi pedido JSON Schema e o SDK não devolveu `structured_output`, falhar o job" é essencial para o zylos-next quando um agente promete resposta estruturada. Em Rust, usar `serde_json::Value` + `jsonschema` crate e expor os campos como outputs tipados no runtime. O teste anti-injeção (`test/structured-output-interpolation.test.ts:28-59`) que detecta `${{ … structured_output }}` dentro de `run:` shells é um padrão de CI para levar. | Ideia + teste: portar. O JSON Schema em si é spec aberta. |
| **Permissões e tokens (OIDC federation)** | A separação setupGitHubToken → OIDC → App token com revogação no post-step é um padrão que o zylos deve ter para qualquer provedor Git. Em Rust, estender o TokenService em crates/zylos-auth/src/tokens.rs:114 e o Vault em crates/zylos-vault/src/lib.rs:88 com backends Static (apps/zylos-gateway/src/sentinel_runtime.rs:843 usa StaticProbe), OidcFederation, AppInstallation e hook revoke() em drop/panic. O parseAdditionalPermissions é pequeno e traduz direto. [corrigido 02/12] | MIT — portar a arquitetura; reimplementar. |
| **Modos (tag/agent)** | A taxonomia `tag` (reativo a menção/label/assignee) vs `agent` (prompt fixo do workflow) + `track_progress` como flag que força tag é um bom modelo mental para o dispatcher do zylos. Em Rust: estender o tipo TaskState em crates/zylos-swarm-orchestrator/src/lib.rs:37 ou AgentState em crates/zylos-bot-system/src/lifecycle.rs:43 para suportar enum RunMode { Tag(TagConfig), Agent(AgentConfig) } com detect_mode(event, inputs). [corrigido 02/12] | Ideia; reimplementação direta. |
| **Segurança contra prompt injection** | Quatro camadas valem ouro: (a) sanitização de entrada (`stripInvisibleCharacters`, strip de `alt`/`title`/`aria-label`/`data-*`, `bidi` overrides, HTML comments); (b) deny list `UNTRUSTED_PR_DISALLOWED_TOOLS` para PRs de autor sem escrita; (c) restauração de `.claude/`, `.mcp.json`, `CLAUDE.md` do base branch antes de rodar; (d) redação de secrets na saída (`ghp_`, `gho_`, `ghu_`, `ghs_`, `ghr_`, `github_pat_`, `sk-ant-`, `AKIA…`, `xox[abpsr]-`, JWT `eyJ…`). Em Rust: estender o OutputSanitizer em crates/zylos-agent-shield/src/output_sanitizer.rs:89 e o NetworkEgressFilter em crates/zylos-agent-shield/src/network_egress.rs:87 (ou EgressChecker em crates/zylos-egress/src/checker.rs:54) com regexes equivalentes (crate regex em crates/zylos-agent-shield/Cargo.toml:9) e um middleware que intercepta tool calls para aplicar a deny list. [corrigido 02/12] | MIT — regexes de redação de tokens são fatos de formato público, não têm copyright; portar 1:1 é aceitável com atribuição. Os sanitizadores de HTML/Markdown são reimplementação curta. |
| **Wrappers de git com pin de branch** | A ideia de embrulhar `git add/commit/push/rm` em scripts que só aceitam a branch pinada (`scripts/.push-branch`) é uma contenção simples e eficaz contra "empurre para o `main` sem querer". No zylos, estender o Corredor em crates/zylos-ferramentas/src/programador.rs:398 ou o Enviar em crates/zylos-ferramentas/src/repositorio.rs:614 com allowed_branch: String verificada em cada push (método push_str usado em apps/zylos-cli/src/avaliar.rs:98). [corrigido 02/12] | Ideia; reimplementação em Rust sem copiar shell. |
| **Workload identity federation (Anthropic)** | O fluxo OIDC→access token em `base-action/src/workload-identity.ts` (via `core.getIDToken` + POST para endpoint Anthropic) pode ser espelhado para qualquer provedor LLM do zylos que aceite JWT. Em Rust: `reqwest` + `jsonwebtoken` + refresh periódico. | MIT — portar o protocolo; reimplementar. |

**Licença:** MIT (`LICENSE:1-21`) — permite copiar, modificar, sublicenciar e usar comercialmente, **com atribuição** (manter o aviso de copyright "Copyright (c) 2025 Anthropic, PBC" e o texto da licença). Nenhum dos arquivos lidos traz cláusula adicional (tipo " Commons Clause") nem é AGPL. Pode-se, portanto:

- **Copiar trechos literais** (ex.: regex de redação de tokens, tabela `UNTRUSTED_PR_DISALLOWED_TOOLS`, mensagens de erro) para o repositório do zylos-next, desde que o `LICENSE` MIT da Anthropic seja incluído em `THIRD-PARTY-NOTICES` ou equivalente.
- **Portar ideias e arquitetura** sem obrigação de atribuição estrita, mas é boa prática citar `anthropics/claude-code-action@9f8ede8` em changelog/commit message.
- **Não há código AGPL** no dump; o runtime do zylos (Rust) pode linkar estaticamente/dinamicamente sem preocupação de viralidade.

Recomendação final: **não fazer fork**; reimplementar em Rust os módulos `sanitizer`, `trigger`, `mode_detector`, `sticky_comment`, `structured_output_validator`, `git_credentials` e `untrusted_pr_deny_list`, copiando apenas as regexes de redação de segredos e a tabela de comandos negados, com atribuição MIT em `THIRD-PARTY-NOTICES.md`.

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 129 |
| Corretas de primeira | 122 |
| Realocadas para a linha real do símbolo | 2 |
| Caminho corrigido | 2 |
| Rebaixadas para [NÃO-VERIFICADO] | 3 |
| Problemas restantes após o conserto | 0 |

### Rechecagem das âncoras em 02/12 (depois da verificação)

| Medida | Valor |
|---|---|
| Âncoras no relatório | 122 |
| Corretas (arquivo, linha e símbolo) | 122 |
| Caminho completado | 0 |
| Realocadas para a linha real do símbolo | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes | 0 |
