# Relatório: vercel/sandbox (descrição factual)

> Caminhos relativos à raiz do clone (`github.com/vercel/sandbox`, commit `a6f070c49152e102971784bbf09244cc0b729f8c`). Análise somente leitura: não foi executado código do repositório, não foram instaladas dependências. Única ferramenta rodada sobre o clone: `~/.claude/scripts/oss-forensics.mjs` (varredura estática, externa ao repo).
> Produzido pela lente REPO_ANALYSIS_PROTOCOL (agente-avaliador-repo) e consolidado pelo coordenador da tríade, que conferiu por amostragem as afirmações-chave (ver seção 11).

## 1. Identificação

- **Repo:** github.com/vercel/sandbox, commit `a6f070c49152e102971784bbf09244cc0b729f8c`, de 2026-11-28 16:39 -0800 (`git log -1`). Clone raso: `git rev-list --count HEAD` = 1, sem histórico local.
- **Licença:** Apache-2.0 (`LICENSE`; campo `license` em `package.json`, `packages/sandbox/package.json`, `packages/vercel-sandbox/package.json`, `packages/vercel-sandbox-mock/package.json`).
- **Linguagens:** TypeScript (SDK, CLI, mock), Dockerfile/HCL (`images/`), Markdown (docs e skill).
- **Tamanho:** 397 arquivos versionados (`git ls-files | wc -l`).

| ext | arquivos | linhas |
|---|---|---|
| .ts | 250 | 43.798 |
| .tsx | 20 | 1.461 |
| .md | 41 | 6.907 |
| .json | 38 | 762 |
| .yaml | 2 | 13.570 (quase tudo `pnpm-lock.yaml`) |
| .yml | 4 | 275 |
| .mjs / .mts / .js | 3 / 2 / 1 | 17 / – / 7 |
| sem extensão (9 Dockerfiles, `sudoers` etc.) | 11 | – |
| .hcl | 1 | – (`images/docker-bake.hcl`) |

- **Versões:** `sandbox` (CLI), `@vercel/sandbox` (SDK) e `@vercel/sandbox-mock`, todos 5.0.0 (três `package.json` e topo dos `CHANGELOG.md`).
- **Tooling:** pnpm 10.30.2 (`packageManager` em `package.json`), turbo 2.9.14, changesets 2.29.4, TypeScript 5.8.3. SDK exige Node `>=22.19.0` (`engines` em `packages/vercel-sandbox/package.json`).

## 2. Propósito e público

- `README.md`: o Vercel Sandbox "allows you to run arbitrary code in isolated Linux microVMs"; sandboxes persistentes por padrão (filesystem vira snapshot ao parar a sessão e é restaurado na retomada).
  - O default de `persistent` não está no cliente: o SDK só repassa `persistent: params.persistent` (`packages/vercel-sandbox/src/api-client/api-client.ts:341`). Decisão server-side: [NÃO-VERIFICADO].
- **Público:**
  - Devs Node/TS que integram execução isolada de código: SDK `@vercel/sandbox`.
  - Uso em terminal: CLI `sandbox`/`sbx`.
  - Testes offline: `@vercel/sandbox-mock`.
- `skills/sandbox/SKILL.md` mira agentes de IA (frontmatter: "Creates isolated Linux MicroVMs... running untrusted code, spinning up dev servers... streaming a sandbox desktop... computer-use agents").
- A CLI sobe agentes de código dentro da sandbox (`create opencode`); agentes suportados: `opencode`, `claude`, `pi`, `codex`, `fx` (`packages/sandbox/src/commands/agents.ts:1`).

## 3. Arquitetura e stack

**Pacotes (`pnpm-workspace.yaml`: `examples/*`, `images/*`, `packages/*`):**

1. **SDK `@vercel/sandbox`** (`packages/vercel-sandbox/src/`): cliente HTTP tipado com zod (`api-client/validators.ts`); não executa nada localmente. Classes:
   - `Sandbox` (`sandbox.ts`): entidade nomeada e persistente.
   - `Session` (`session.ts:138-143`): "a running VM instance within a Sandbox".
   - `Command` / `CommandFinished` (`command.ts`).
   - `FileSystem` (`filesystem.ts`): API estilo `node:fs`.
   - `SandboxUser` (`sandbox-user.ts`), `Snapshot` (`snapshot.ts`), `defineSandboxProxy` (`proxy.ts`).
2. **CLI `sandbox`** (`packages/sandbox/`):
   - `cmd-ts`; binário `bin/sandbox.mjs` importa `../dist/sandbox.mjs` e chama `main()`.
   - Subcomandos carregados sob demanda (`src/app.ts:8-43`); depende do SDK via `workspace:*`.
   - Shell interativo via WebSocket (`ws`) em `src/interactive-shell/interactive-shell.ts`.
3. **Mock `@vercel/sandbox-mock`** (`packages/vercel-sandbox-mock/`):
   - Reexporta o SDK real (`src/index.ts:1`, `export * from "@vercel/sandbox"`).
   - Injeta `fetch` em memória (`src/server/mock-server.ts:134-135`) e credenciais fictícias (`token: "mock-sandbox-token"`, `teamId: "mock-team"`, `mock-server.ts:116-118`).
   - Comandos rodam no `just-bash` sobre FS em memória (`src/server/executor.ts:1,59`).
4. **Imagens gerenciadas** (`images/`): Dockerfiles das imagens `vercel/sandbox/*` publicadas no Vercel Container Registry (`images/README.md`); alvos `ubuntu`, `node`, `python`, `universal`, `arch` e variantes `al-*` (Amazon Linux) (`images/docker-bake.hcl:122-130`). Imagens expostas no SDK: `universal`, `node:22/24/26`, `python:3.14`, `ubuntu`, `arch` (tipo `ManagedImage` em `packages/vercel-sandbox/src/constants.ts`).
5. **Exemplos** (`examples/`): ai-example (Next.js), charts-python, dev-server, filesystem-snapshots, install-packages, private-repo, sandbox-basics, workflow-code-runner.

**Fluxo de dados SDK -> API HTTP -> microVM:**

- URL base default `https://api.vercel.com` (`api-client/api-client.ts:181`), sobrescrevível por `baseUrl`.
- Endpoints (`api-client/api-client.ts`):
  - `POST /v3/sandboxes` (criar); `/v2/sandboxes/{name}` (get/resume/update/delete); `/v2/sandboxes/{name}/fork`.
  - `/v2/sandboxes/sessions/{id}` e sob ele: `/cmd`, `/cmd/{id}`, `/cmd/{id}/logs`, `/cmd/{id}/kill`, `/cmd/{id}/stdin`, `/fs/mkdir`, `/fs/read`, `/fs/write`, `/interactive`, `/network-policy`, `/extend-timeout`, `/snapshot`, `/stop`.
  - `/v2/sandboxes/snapshots`, `/v2/sandboxes/snapshots/{id}`, `/v2/sandboxes/snapshots/tree`.
- **Retry:** `api-client/with-retry.ts` repete em erro de rede, 429 e 5xx (`retries: 2`, `minTimeout: 400`, `factor: 2`).
- **Upload:** stream tar+gzip (`api-client/file-writer.ts:52-54`, `tar-stream` + `zlib.createGzip`).
- **Domínios públicos:** `https://{subdomain}.vercel.run` (`session.ts:756`).
- **MicroVM:** isolamento (hipervisor, kernel, rede) é server-side e não está no repo: [NÃO-VERIFICADO].
- **Workflow:** diretiva `"use step"` nos métodos (22 em `sandbox.ts`, 20 em `filesystem.ts`, 13 em `session.ts`, 8 em `command.ts`, 5 em `snapshot.ts`); classes implementam `WORKFLOW_SERIALIZE`/`WORKFLOW_DESERIALIZE` (`@workflow/serde`; testes `*.serialize.test.ts`). Raiz depende de `workflow 4.2.0-beta.73` (`package.json`).

## 4. Funcionalidades principais

- **Criar sandbox:** `Sandbox.create` (`packages/vercel-sandbox/src/sandbox.ts:798`), parâmetros em `BaseCreateSandboxParams` (`sandbox.ts:44+`): `name`; `source` git (`depth`/`revision`, opcional `username`/`password`), tarball ou snapshot; `image`; `ports` (até 15 segundo doc comment em `sandbox.ts:75-77`); `timeout` (ms); `resources.vcpus`; `networkPolicy`, `networkId`, `env`, `tags`; `region`, `failoverRegions`, `mounts`; `persistent: boolean | "processes"`; `credentials: { npm?: true }`; `snapshotExpiration`, `expiryNotificationLeadTime`, `keepLastSnapshots`, `onResume`.
- **Obter / criar-ou-obter / fork:** `Sandbox.get` (`sandbox.ts:927`), `Sandbox.getOrCreate` (`:996`), `Sandbox.fork` (`:874`).
- **Retomada automática:** `withResume` cria nova sessão quando a anterior está stopped/stopping/snapshotting (`sandbox.ts:1110-1160`, `getSandbox` com `resume: true`); hook `onResume` dispara quando `resumed`.
- **Persistência de processos:** `persistent: "processes"` é beta e exige habilitação no time (`.changeset/persistent-processes.md`).
- **Comandos:** `runCommand` (inclusive `detached`) (`sandbox.ts:1173-1217`), `getCommand` (`:1220`); em `command.ts`: `wait`, `output`, `stdout`, `stderr`, `kill(signal)`, `writeStdin`, `closeStdin`; execução como root com `sudo: true`.
- **Filesystem:** `mkDir`, `readFile`, `readFileToBuffer`, `downloadFile`, `writeFiles` (`sandbox.ts:1238-1336`); classe `FileSystem` (`filesystem.ts:237+`): `readFile`, `writeFile`, `appendFile`, `mkdir`, `readdir`, `stat`, `lstat`, `unlink`, `rm`, `rmdir`, `rename`, `copyFile`, `access`, `exists`, `chmod`, `chown`, `symlink`, `readlink`, `realpath`, `truncate`, `mkdtemp`.
- **Shell interativo:** `openInteractive` (`sandbox.ts:1250`); na CLI, `connect` (aliases `ssh`, `shell`), WebSocket com token na query string (`packages/sandbox/src/interactive-shell/interactive-shell.ts:117`).
- **Portas e domínios:** `domain(port)` (`sandbox.ts:1358`) -> `https://{subdomain}.vercel.run` (`session.ts:756`); comando CLI `domain`.
- **Timeouts:** `timeout` na criação, `extendTimeout` (`sandbox.ts:1445`), `update({timeout,...})` (`sandbox.ts:1787`); `SessionStopReason` inclui `"timeout"` (`constants.ts`).
- **Ciclo de vida:** `stop` (`sandbox.ts:1369`), `delete` (por volta de `sandbox.ts:1889`), `update` (persistent, vcpus, timeout, region, mounts etc.), `listSessions`, `listSnapshots`.
- **Snapshots:** `sandbox.snapshot()` (por volta de `sandbox.ts:1755`); classe `Snapshot` com `list`, `tree`, `get`, `delete` (`snapshot.ts:167-279`); retenção via `snapshotExpiration` e `keepLastSnapshots{count, expiration, deleteEvicted}`.
- **Network policy** (`packages/vercel-sandbox/src/network-policy.ts`):
  - Modos `"allow-all"` (default, pelo doc comment), `"deny-all"` e objeto.
  - Objeto: allowlist de domínios com wildcard `*.`; `subnets.allow/deny` em CIDR (deny tem precedência); regras por domínio com `match` opcional (path exact/startsWith/regex RE2, method, queryString, headers) e uma ação: `transform` (injetar headers, p.ex. credenciais no egress), `forwardURL` (encaminhar a proxy HTTPS), `response` (resposta sintética).
  - Alteração em runtime: `updateNetworkPolicy` (`sandbox.ts:1416`); parser público `parseNetworkPolicy` (`utils/network-policy.ts`).
- **Proxy de egress:** `defineSandboxProxy` (`packages/vercel-sandbox/src/proxy.ts`) valida o token OIDC enviado pela sandbox: issuer `https://oidc.vercel.com` (`proxy.ts:266-271`); `jwtVerify` com JWKS remoto e `audience` = URL de forward (`proxy.ts:274-278`), tolerância 60 s; extrai `team_id`, `project_id`, `sandbox_id`, `sandbox_name`; rejeição -> 403 por default.
- **Usuários e grupos:** `createUser`, `asUser`, `createGroup`, `addUserToGroup`, `removeUserFromGroup`, `getDefaultUser` (`sandbox.ts:1467-1722`), implementados como comandos `sudo: true`; execução como outro usuário via `sudo -u` (`sandbox-user.ts:61-93`); nomes validados por `validateName` (`utils/validate-name.ts`).
- **Mounts de drives:** `mounts` com `Drive` ou `{drive, mode: "read-write"|"snapshot"}` (`sandbox.ts:211-231`). Implementação vem do pacote externo `@vercel/drives` 1.0.0, reexportado em `src/index.ts`; código fora deste repo: [NÃO-VERIFICADO].
- **Credenciais npm:** `credentials: { npm: true }` (`sandbox.ts:204-206`); `skills/sandbox/SKILL.md:184` diz que a Vercel injeta as credenciais npm do time via network policy (server-side: [NÃO-VERIFICADO]).
- **Regiões:** 19 regiões tipadas, default `iad1` (`constants.ts`).
- **Auth/OIDC:** ver seção 7.

## 5. Modelo de extensão, integrações e APIs expostas

- **Exports `@vercel/sandbox`** (`packages/vercel-sandbox/package.json`): `"."`, `"./proxy"`, `"./dist/auth/index.js"`, `"./package.json"` (ESM e CJS). Símbolos (`src/index.ts`): `Sandbox`, `Session`, `SandboxUser`, `SandboxUserAlreadyExistsError`, `Snapshot`, `Command`, `CommandFinished`, `FileSystem`, `APIError`, `StreamError`, `DriveAPIError`, `withAuthHeaders`, `AuthHeadersProvider`, `defineSandboxProxy`, `parseNetworkPolicy`, `NetworkPolicyParseError`, `DEFAULT_SANDBOX_REGION`, tipos, e `export * from "@vercel/drives"`.
- **Exports `@vercel/sandbox-mock`:** `"."` e `"./proxy"`; também `setupSandbox`, `command` (handlers stubados) e tipo `IFileSystem` (`packages/vercel-sandbox-mock/src/index.ts`).
- **Pontos de extensão do SDK:** `fetch` injetável (`base-client.ts:54`); `getAuthHeaders` (`AuthHeadersProvider`, por requisição, suporte a nonce DPoP RFC 9449 em `api-client/auth-headers.ts`); `baseUrl`; `onResume`.
- **Comandos da CLI** (`packages/sandbox/src/app.ts:8-43`): list (`ls`), create, sh, fork, config, copy (`cp`), read (`cat`), write, exec, connect (`ssh`/`shell`), stop, extend, commands, domain, users, groups, remove (`rm`), run, snapshot, snapshots, sessions, drives, telemetry, login, logout. Aliases em `src/command-metadata.ts`; agentes de `create` em `src/commands/agents.ts`; binários `sandbox` e `sbx` (`bin` em `packages/sandbox/package.json`).
- **Skill:** `skills/sandbox/SKILL.md` (1.404 linhas, `metadata.author: Vercel Inc.`, `version "2.0"`): documentação de uso para agentes com exemplos; inclui streaming de desktop via "screen-relay" com X11/XFCE (`SKILL.md:1034-1043`).
- **Integração Workflow:** `"use step"` + `@workflow/serde` (seção 3); exemplo em `examples/workflow-code-runner/`.

## 6. Estado, persistência e memória

- **Server-side** (implementação fora do repo, [NÃO-VERIFICADO]): filesystem persistente entre sessões, snapshots com expiração/retenção, drives, processos persistentes (beta).
- **Estado no cliente SDK:** instância `Sandbox` guarda metadados e a `Session` atual (`sandbox.ts:393+`), deduplica retomadas com `resumePromise` (`:1110-1117`); `Command` cacheia saída (`getCachedOutput`, `command.ts:300`); cache LRU de JWKS no proxy, até 100 entradas (`proxy.ts:15`).
- **Cache de credenciais em dev:** `cachedGenerateCredentials` em memória sem expirar; comentário: "cached indefinitely and will not be refreshed even if the token expires" (`packages/vercel-sandbox/src/utils/dev-credentials.ts:27-30`).
- **Arquivos locais:** `auth.json` no diretório de dados da Vercel CLI (XDG `com.vercel.cli` ou legado `~/.now`) com `token`, `refreshToken`, `expiresAt` (`packages/vercel-sandbox/src/auth/file.ts:59-78`); `telemetry.json` em XDG `sandbox-cli` (`packages/sandbox/src/telemetry/index.ts:27-46`).
- **Serialização:** `SerializedSandbox`, `SerializedSnapshot`, `SerializedCommand`, `SerializedCommandFinished` reidratam objetos entre steps de workflow.
- **Mock:** estado todo em memória (registro de sandboxes, FS just-bash, snapshot-fs, tar) em `packages/vercel-sandbox-mock/src/server/`.

## 7. Segurança, isolamento e supply-chain

- **Resolução de credenciais** (`packages/vercel-sandbox/src/utils/get-credentials.ts`):
  1. Objeto `{token, teamId, projectId}` completo ou vazio; com `getAuthHeaders`, `token` vira opcional (`:125-162`).
  2. Token OIDC via `@vercel/oidc` `getVercelOidcToken` (`:59-79`). `project_id`/`owner_id` extraídos por decode base64url do payload, sem verificação de assinatura no cliente (`:183-196`); verificação fica no servidor.
  3. Se OIDC falha em dev interativo (`NODE_ENV` diferente de production, sem `CI`, stdin/stdout TTY; `dev-credentials.ts:11-18`): fluxo OAuth device-authorization (RFC 8628) contra `https://vercel.com` (`auth/oauth.ts:9`) com refresh; pode criar projeto default `vercel-sandbox-default-project` via `POST /v11/projects` (`auth/project.ts:196-214`).
- **`auth.json`** gravado com `fs.writeFileSync` sem `mode` explícito (`auth/file.ts:77`): permissão depende do umask.
- **DPoP:** headers por requisição com reenvio no desafio `use_dpop_nonce` (`api-client/auth-headers.ts`).
- **Token na URL:** shell interativo põe o token na query string do WebSocket (`packages/sandbox/src/interactive-shell/interactive-shell.ts:117`).
- **Dentro da VM:** `images/al-base/sudoers` tem `vercel-sandbox ALL=(ALL) NOPASSWD:ALL` (linha 30) e `Defaults !env_reset` (linha 25). O mesmo padrão aparece em `images/ubuntu/Dockerfile:16-18` (usuário `ubuntu`) e `images/arch/Dockerfile:15-17` (usuário `arch`). Usuário default é sudoer sem senha.
- **Network policy:** default `allow-all` (doc em `network-policy.ts`); enforcement por proxy server-side: [NÃO-VERIFICADO].
- **Telemetria da CLI:** ligada por default (`readTelemetryConfig()?.enabled ?? true`, `packages/sandbox/src/telemetry/index.ts:112`); envia para `https://telemetry.vercel.com/api/sandbox-cli/v1/events` (`:13`); opt-out por `VERCEL_SANDBOX_TELEMETRY_DISABLED`, `VERCEL_TELEMETRY_DISABLED`, `sandbox telemetry disable`, ou `vercel telemetry disable` quando embutida. Checagem de versão em `https://registry.npmjs.org/sandbox/latest` (`src/util/check-latest-version.ts:7`).
- **SDK user-agent:** inclui versão, Node, OS, arch e agente de IA detectado por `@vercel/detect-agent` (`api-client/api-client.ts:257-267`); detecção respeita opt-out (`utils/detect-agent.ts:11-16`).
- **Dependências de runtime:**
  - SDK (14): @vercel/detect-agent, @vercel/drives, @vercel/oidc, @workflow/serde (beta), async-retry, jose, jsonlines, lru-cache, ms, picocolors, tar-stream, undici, xdg-app-paths, zod.
  - CLI: @vercel/sandbox, async-retry, debug, ws, zod.
  - Mock: just-bash, tar-stream.
- **Hooks de instalação:** nenhum `preinstall`/`install`/`postinstall`/`prepare` nos `package.json` versionados (grep sem resultado).
- **Lockfile / release:** `pnpm-lock.yaml` com `lockfileVersion` 9.0 e 1.416 entradas `integrity`; `pnpm-workspace.yaml:10` `minimumReleaseAge: 2880` (48 h), com exceções `@vercel/drives` e `undici` (`minimumReleaseAgeExclude`); `.npmrc` `provenance = true`; job de publish com `id-token: write` (`.github/workflows/publish.yml`); Dependabot npm semanal (`.github/dependabot.yml`).
- **Imagens:** Node e Python baixados das fontes oficiais via `curl`/`wget` (`images/node/Dockerfile:15`, `images/python/Dockerfile:20-21`); só o Python confere sha256 (`sha256sum --check --strict`). Sem checagem de hash observada no Node das imagens ubuntu/universal nem em `images/al-node/Dockerfile:7` (curl direto para tar); `images/al-base/Dockerfile:52` baixa tarball do git do GitHub sem hash.
- **Resultado da lente de repo (threat-db + forense):**
  - `~/.claude/threat-db.yaml` (3.704 linhas): nenhuma entrada para `vercel/sandbox`, `@vercel/sandbox` ou `sandbox` (npm). Único hit "vercel" é o domínio de terceiro `openclawcli.vercel.app`, sem relação.
  - `oss-forensics.mjs`: veredito automático **"NÃO CLONAR"** (score 770, exit 1). Único achado crítico: `[phone-home] packages/sandbox/src/telemetry/index.ts`, que é a telemetria declarada com opt-out descrita acima. Restante: dezenas de `[leitura-env-proprio]` (leitura normal de env) e um `[ofuscacao]` em `packages/sandbox/CHANGELOG.md:565`, falso positivo (lista de links de commit).
  - Leitura: o veredito automático é disparado por telemetria do próprio fornecedor, já documentada; não houve sinal de execução remota oculta, colheita de credencial nem hook de instalação. Não registrar como "repo malicioso".
  - `osv-gate.mjs` não rodado (consulta rede); `npm view` / atribuição do nome do pacote não feitos: [NÃO-VERIFICADO]. Campo `repository` dos três `package.json` aponta para `https://github.com/vercel/sandbox.git`.

## 8. Observabilidade, testes, CI e maturidade

- **Testes (vitest)**, contagem aproximada por regex `it(`/`test(`:

| pacote | arquivos `*.test.*` | casos aprox. |
|---|---|---|
| `packages/sandbox` | 36 | 333 |
| `packages/vercel-sandbox` | 27 | 518 |
| `packages/vercel-sandbox-mock` | 21 | 229 |

- **Integração:** testes contra API real atrás de `describe.skipIf(process.env.RUN_INTEGRATION_TESTS !== "1")` (`command.test.ts:10`, `fork.test.ts:5`, `sandbox-user.test.ts:143`, `sandbox.test.ts:1132`). `RUN_INTEGRATION_TESTS` não aparece em `.github/` nem em `turbo.json`; logo, no CI só rodam unitários e mock (conclusão por grep, não confirmada em run).
- **CI:**
  - `publish.yml`: push e pull_request; Node 24.22.3; `pnpm install`, `pnpm run build`, `pnpm test`; em `main`, `changesets/action` faz version e publish; cache remoto do turbo (`TURBOREPO_REMOTE_CACHING_TOKEN`).
  - `build-images.yml`: em PR, bake com `push: false`, amd64 e arm64.
  - `publish-images.yml`: push e dispatch, login no VCR por OIDC.
- **Versionamento:** changesets; 4 pendentes em `.changeset/`. Entradas `## ` nos `CHANGELOG.md`: 90 (CLI), 78 (SDK), 23 (mock).
- **Logging:** SDK `utils/log.ts` escreve em stderr com prefixo `[vercel/sandbox]` (picocolors); CLI usa `debug` (26 chamadas fora de testes); telemetria tem modo debug `VERCEL_TELEMETRY_DEBUG`.
- **Maturidade:** major 5, org oficial `vercel`, com `.vercel.approvers`, `CONTRIBUTING.md`, `AGENTS.md` (regras de changeset). Stars, idade e cadência de commits não consultados: [NÃO-VERIFICADO].

## 9. Limitações e lacunas observadas

- Isolamento microVM, enforcement da network policy, injeção de credenciais npm, default de `persistent` e limites de recursos/timeout são server-side; o repo contém só cliente, mock e imagens.
- Dependência obrigatória de conta/API Vercel; não há backend self-hosted no repo. O mock (just-bash) só emula: `sudo` é no-op, tudo roda como root, subconjunto de flags GNU, sem rede real (`packages/vercel-sandbox-mock/src/server/executor.ts:25-29,104`).
- `@vercel/drives` e o runtime workflow são pacotes externos; `workflow`/`@workflow/serde` em beta.
- SDK só JS/TS, Node >= 22.19; sem SDK Python neste repo.
- Cache de credenciais de dev não expira (`dev-credentials.ts:27-30`).
- `auth.json` gravado sem `mode` restrito (`auth/file.ts:77`).
- Token na query string do WebSocket (`interactive-shell.ts:117`).
- Telemetria da CLI ligada por default (`telemetry/index.ts:112`).
- Algumas imagens baixam binários sem conferir hash (só Python confere).
- Testes de integração não rodam no CI, pelos workflows lidos.
- Clone raso: histórico, cadência e autoria não analisados.

## 10. Lentes executadas e skips

- **REPO_ANALYSIS_PROTOCOL: executada** (agente-avaliador-repo, leitura do clone local).
  - Etapa 0: threat-db sem hit; `oss-forensics.mjs` rodado (resultado na seção 7).
  - Etapas 1 e 4: leitura do código, código prevalece sobre README.
  - Etapa 12: licença Apache-2.0 nos três pacotes.
  - Etapas 2 e 5 (atribuição via `gh`/`npm view`, stars, ecossistema): não feitas (offline), [NÃO-VERIFICADO].
  - Etapas 6 a 9 (cruzamento com stack local): fora do escopo por instrução (descrição factual, sem comparação).
  - GPU local: nenhum requisito (cliente HTTP + imagens Docker remotas; sem torch/CUDA/Ollama nas deps).
- **REA: SKIP.** Não há binário distribuído a analisar: pacotes são TS compilado (tsdown) a partir do fonte presente; o isolamento microVM é server-side, fora do repo.
- **mimic: SKIP.** Sem API viva a capturar; não rodamos contra conta Vercel. O mock (`packages/vercel-sandbox-mock/src/server/mock-server.ts`) já documenta o contrato HTTP de forma executável, se for preciso depois.

## 11. Conferência do coordenador (amostragem, juiz != gerador)

Conferido diretamente no clone, depois do relatório da lente:

| afirmação | prova | status |
|---|---|---|
| Base URL default `https://api.vercel.com` | `packages/vercel-sandbox/src/api-client/api-client.ts:181` | confirmado |
| OIDC decodificado sem verificar assinatura | `packages/vercel-sandbox/src/utils/get-credentials.ts:183-196` | confirmado |
| Telemetria ligada por default, destino telemetry.vercel.com | `packages/sandbox/src/telemetry/index.ts:13` e `:112` | confirmado |
| `vercel-sandbox` sudo sem senha e `!env_reset` | `images/al-base/sudoers:25,30` | confirmado; mesmo padrão em `images/ubuntu/Dockerfile` e `images/arch/Dockerfile` |
| Mock reexporta SDK e injeta credenciais fictícias | `packages/vercel-sandbox-mock/src/index.ts:1`, `src/server/mock-server.ts:117` | confirmado |
| Token na query do WebSocket | `packages/sandbox/src/interactive-shell/interactive-shell.ts:117` | confirmado |
| `auth.json` sem `mode` | `packages/vercel-sandbox/src/auth/file.ts:77` | confirmado |
| `minimumReleaseAge: 2880` | `pnpm-workspace.yaml:10` | confirmado |

As demais afirmações vêm da lente de repo e não foram reconferidas uma a uma.
