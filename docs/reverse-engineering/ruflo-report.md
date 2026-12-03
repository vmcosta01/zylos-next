# ruflo: relatório factual de engenharia reversa

> Alvo: `github.com/ruvnet/ruflo` @ `2d4180f662b44ccd9617fa7756e97e52afcc82bb` (data do commit: 2026-11-28).
> Clone local, só leitura. Nenhum código do repositório foi executado e nenhuma dependência foi instalada.
> Todos os caminhos são relativos à raiz do clone. `[NÃO-VERIFICADO]` = não conferido no código. `[SÓ-DOC]` = só documentação afirma.
> Escopo: descrição. Não há comparação com outros sistemas.

## 1. Identificação

| campo | valor | âncora |
|---|---|---|
| Repo / commit | ruvnet/ruflo @ 2d4180f | `git log -1` no clone |
| Histórico | clone **raso** (`git rev-parse --is-shallow-repository` = true, 1 commit visível): frequência de commits e número de autores **[NÃO-VERIFICADO]** | — |
| Licença | MIT, "Copyright (c) 2024-2026 ruvnet" | `LICENSE` |
| Nome / versão npm | raiz `claude-flow` 3.80.12; CLI `@claude-flow/cli` 3.80.12; pacote guarda-chuva `ruflo` 3.80.12 | `package.json`, `v3/@claude-flow/cli/package.json`, `ruflo/package.json` |
| Arquivos versionados | 8.868 (`git ls-files`) | — |
| Linguagens (por número de arquivos) | `.ts` 4.231 · `.md` 2.314 · `.json` 609 · `.mjs` 527 · `.sh` 202 · `.svelte` 85 · `.tsx` 79 · `.js` 76 · `.cjs` 43 · `.rs` 39 | `git ls-files` agrupado por extensão |
| LOC | TypeScript sem `.d.ts`: ~1,04 milhão de linhas (testes incluídos) · Rust: ~8,4 mil linhas | `wc -l` em `git ls-files` |
| Distribuição por diretório | `v3/` 4.650 · `plugins/` 2.291 · `ruflo/` 571 · `docs/` 423 · `.claude/` 372 · `scripts/` 182 · `.agents/` 145 · `tests/` 80 · `.github/` 48 · `chatgpt-plugin/` 30 | `git ls-files`, agrupado pelo primeiro nível |

## 2. Propósito e público

- Ele se apresenta como "agent meta-harness for Claude Code and Codex": uma camada de execução em volta do Claude Code e do Codex, com agentes especializados, swarms coordenados, memória "self-learning", federação entre máquinas e guardrails (`ruflo/README.md`, linhas iniciais; `README.md`).
- Descrição npm: "Enterprise AI agent orchestration for Claude Code. Deploy 60+ specialized agents in coordinated swarms…" (`package.json` `description`). O README fala em "100+ specialized agents" (`ruflo/README.md`), então os números divergem entre os documentos do próprio projeto.
- Público: desenvolvedores que usam Claude Code ou Codex. A instalação é `npx ruflo init`, que configura o projeto (`ruflo/README.md`; `v3/@claude-flow/cli/src/init/`).
- Modelo de execução declarado pelo próprio projeto: as ferramentas MCP **coordenam** e quem **executa** é o Task tool do Claude Code. Em `CLAUDE.md:87-93`: "Never use MCP tools alone for execution — Task tool agents do the actual work".

## 3. Arquitetura e stack

**Stack:** Node.js ESM + TypeScript (`"type": "module"`, `tsc`, `vitest`), servidor MCP próprio, SQLite via `sql.js` (WASM) com `better-sqlite3` opcional, Express/ws para os transportes HTTP/WebSocket, alguns crates Rust/WASM (`v3/@claude-flow/cli/package.json` dependencies).

**Camadas, de fora para dentro:**

1. **Entrada.** `bin/cli.js` só importa `v3/@claude-flow/cli/bin/cli.js` (`bin/cli.js`). O CLI expõe os binários `claude-flow`, `cli` e `claude-flow-mcp` (`v3/@claude-flow/cli/package.json` `bin`). O pacote `ruflo` tem o seu próprio `bin/ruflo.js` (`ruflo/package.json`).
2. **CLI.** São ~90 arquivos de comando em `v3/@claude-flow/cli/src/commands/` (por exemplo `agent.ts`, `swarm.ts`, `task.ts`, `memory.ts`, `hooks.ts`, `hive-mind.ts`, `mcp.ts`, `init.ts`, `neural.ts`, `federation.ts`, `security.ts`, `doctor.ts`, `daemon.ts`, `providers.ts`, `route.ts`, `plugins.ts`). Há parser próprio (`src/parser.ts`) e `commander` nas dependências.
3. **Servidor MCP.** `v3/@claude-flow/cli/src/mcp-server.ts` (1.530 linhas) aceita os transportes stdio, http e websocket (linha 60). As ferramentas ficam em `src/mcp-tools/` (73 arquivos).
4. **Pacotes de domínio** (`v3/@claude-flow/*`). Os principais, por número de arquivos: `cli` 1.897, `mcp` 270, `memory` 142, `guidance` 127, `shared` 108, `swarm` 105, `neural` 88, `codex` 88, `plugins` 86, `plugin-agent-federation` 76, `security` 75, `browser` 68, `plugin-iot-cognitum` 63, `testing` 42, `aidefence` 37, `hooks` 36, `claims` 36, `embeddings` 35, `providers` 19.
5. **Rust.** O workspace (`Cargo.toml`) tem como membros `v3/crates/ruflo-federation-peer` e `v3/crates/ruflo-agntcy`. Ficam fora dele `v3/crates/ruflo-watermark` e `v3/plugins/gastown-bridge` (este último é um workspace WASM separado). Também há um kernel WASM em `v3/@claude-flow/guidance/wasm-kernel`.
6. **Subprojeto `ruflo/`.** Contém `docker-compose*.yml`, `server.json` e `src/{chat-ui,ruvocal,mcp-bridge,nginx,config}`. `ruvocal` é uma app Svelte que tem um `.wasm` versionado (`ruflo/src/ruvocal/static/wasm/rvagent_wasm_bg.wasm`).

**Fluxo de dados de um comando típico (verificado em `swarm_init` e `agent_spawn`):**
- `swarm_init` gera um `swarmId` e grava um **registro de coordenação** em JSON, `swarm-state.json`, protegido por lock (`v3/@claude-flow/cli/src/mcp-tools/swarm-tools.ts:35-36, 306-330`). O próprio comentário diz que o CLI termina logo depois e que o PID não representa o tempo de vida do swarm (linhas 326-329).
- `agent_spawn` cria um `AgentRecord` (status, health, model, provider) em `.claude-flow/agents/store.json` (`src/mcp-tools/agent-execute-core.ts:18-20, 23-48`; `agent-tools.ts:352`).
- A execução de fato (`agent_execute`) despacha o prompt para um provedor LLM: Anthropic, OpenRouter ou Ollama, escolhido pelas variáveis `ANTHROPIC_API_KEY`, `OPENROUTER_API_KEY` e `RUFLO_PROVIDER` (`agent-execute-core.ts:1-9, 181-197`).
- O consenso (raft/byzantine/gossip) usa por padrão `LocalTransport`, que roda **dentro do mesmo processo**. Há uma `FederationTransport` opcional com envelopes Ed25519 sobre WS (`v3/@claude-flow/swarm/src/consensus/transport.ts:1-30`). O mesmo cabeçalho admite que, antes disso, as mensagens "never actually crossed a process or node boundary".

## 4. Funcionalidades principais

| funcionalidade | âncora | observação |
|---|---|---|
| Servidor MCP com ~335 nomes de ferramenta distintos | `v3/@claude-flow/cli/src/mcp-tools/*.ts` (contagem por regex de `name:` no formato x_y) | contagem aproximada. O plugin `ruflo-core` declara "300+ tools" (`plugins/ruflo-core/.claude-plugin/plugin.json`) |
| Swarm / topologias / APSC | `src/mcp-tools/swarm-tools.ts`; `v3/@claude-flow/swarm/src/{topology-manager,queen-coordinator,unified-coordinator,agent-pool,message-bus}.ts` | o estado do swarm é um registro JSON (ver §3) |
| Consenso raft / byzantine / gossip | `v3/@claude-flow/swarm/src/consensus/{raft,byzantine,gossip}.ts` | em processo por padrão. A versão federada é opcional |
| Hive-mind (rainha + workers) | `src/commands/hive-mind.ts`, `src/mcp-tools/hive-mind-tools.ts` | chama o binário `claude`. `--dangerously-skip-permissions` só entra se o usuário passar a flag explícita (`hive-mind.ts:290-305, 634`) |
| Agentes e execução por LLM | `src/mcp-tools/agent-tools.ts`, `agent-execute-core.ts`; `v3/@claude-flow/providers/src/{anthropic,openai,google,cohere,ollama,ruvector}-provider.ts` | execução real via provedor. Roteamento de modelo em `src/ruvector/neural-router.ts` |
| Terminal persistente via MCP | `src/mcp-tools/terminal-tools.ts:146-200` (terminal_create, terminal_execute, terminal_list, terminal_close, terminal_history) | `terminal_execute` roda o comando com `execSync` de `node:child_process` (import na linha 17). A validação da string é só de tipo e tamanho (`validateText`, limite de 10.000 caracteres) |
| Memória vetorial / AgentDB / HNSW | `src/memory/memory-initializer.ts`; `v3/@claude-flow/memory/src/{agentdb-backend,hnsw-index,hybrid-backend,consolidator}.ts` | ver §6 |
| Neural / "aprendizado" | `v3/@claude-flow/neural/src/{sona-manager,reasoning-bank,pattern-learner,moe-router,flash-attention}.ts`; `src/mcp-tools/neural-tools.ts` | `Math.random` aparece só em IDs (`neural-tools.ts:348,439,724`). A eficácia do aprendizado não foi medida **[NÃO-VERIFICADO]** |
| Hooks do Claude Code (pre-bash, post-edit, route, session-restore, session-end) | `src/init/settings-generator.ts:222-300`; `v3/@claude-flow/hooks/src/` | instalados por `init` |
| Guidance / gates / prova | `v3/@claude-flow/guidance/src/{gates,proof,ledger,trust,truth-anchors,continue-gate,adversarial}.ts` | — |
| Segurança / aidefence | `v3/@claude-flow/security/src/{safe-executor,path-validator,input-validator,tool-output-guardrail,mcp-caller-identity,keychain-adapter}.ts`; `v3/@claude-flow/aidefence/src/` | — |
| Federação entre máquinas (Ed25519, A2A) | `v3/@claude-flow/plugin-agent-federation/src/{a2a,transport,mcp-tools.ts}`; `v3/crates/ruflo-federation-peer` | — |
| Browser automation | `v3/@claude-flow/browser/`; `src/mcp-tools/browser-*.ts` | depende do binário global `agent-browser` (ver §7) |
| Funnel (mensagens/promo, telemetria, créditos, payout) | `src/funnel/*.ts` | ver §7 |
| Benchmarks, doctor, cost tracker | `src/commands/{benchmark,gaia-bench,doctor,cost}.ts`; `src/mcp-tools/performance-tools.ts` | os benchmarks usam dados sintéticos (`Math.random`, `performance-tools.ts:319-326, 471-478`) |

## 5. Modelo de extensão, integrações e APIs expostas

- **MCP:** transportes stdio, http e websocket (`src/mcp-server.ts:60`). Um `mcp start` em http ou websocket sem token configurado recorre a um bearer token gravado em `~/.claude-flow/mcp-http-token` com modo 0600 (`mcp-server.ts:271-277`). Registro sugerido no Claude Code: `claude mcp add ruflo -- npx -y SPEC mcp start`, em que SPEC é o pacote fixado pelo init (`src/init/executor.ts:2312`). `init` também sugere registrar `ruv-swarm` e `flow-nexus` (`executor.ts:2315-2316`; `src/init/mcp-generator.ts:124-130`).
- **Plugins Claude Code:** um marketplace em `.claude-plugin/marketplace.json` aponta para `./plugins/NOME`. São 48 plugins em `plugins/` (por exemplo `ruflo-core`, `ruflo-swarm`, `ruflo-rag-memory`, `ruflo-federation`, `ruflo-aidefence`, `ruflo-browser`, `ruflo-neural-trader`). Cada um segue o formato `.claude-plugin/plugin.json` + `.mcp.json` + `agents/ commands/ hooks/ skills/ scripts/` (`plugins/ruflo-core/`).
- **SDK de plugins interno:** `v3/@claude-flow/plugins/src/{sdk,registry,hooks,providers,security,integrations}`. A verificação de plugin fica em `src/commands/plugins-verify.ts`.
- **Artefatos para Claude Code versionados:** `.claude/` tem 108 agentes `.md`, 38 skills `SKILL.md`, 168 comandos e helpers `.cjs`/`.mjs`/`.sh` em `.claude/helpers/`. Há também `.agents/` com skills espelhadas (`git ls-files`).
- **Codex:** pacote `v3/@claude-flow/codex`.
- **ChatGPT:** `chatgpt-plugin/` (`application/`, `skills/`, `CHECKSUMS.sha256`).
- **Provedores LLM:** Anthropic, OpenAI, Google, Cohere, Ollama, RuVector (`v3/@claude-flow/providers/src/`), mais OpenRouter na execução de agente (`agent-execute-core.ts:181-197`).
- **Rust/WASM:** a ligação com o JS acontece por pacotes npm publicados (`@ruvector/rabitq-wasm`, `@ruvector/learning-wasm`, `ruv-fann-wsp*`) e pelo `.wasm` versionado em `v3/@claude-flow/guidance/wasm-pkg/`. A ligação de cada crate local com o JS é **[NÃO-VERIFICADO]**.

## 6. Estado, persistência e memória

- **Memória principal:** SQLite (`sql.js`). O caminho padrão é `.swarm/memory.db` na raiz do projeto (`src/memory/memory-initializer.ts:187-225`). Também procura caminhos legados (`memory.db`, `.claude/memory.db`, `data/memory.db`, `.claude-flow/memory.db`), nas linhas 1515-1518.
- **Tabelas** (`memory-initializer.ts:306-613`): `memory_entries`, `patterns`, `pattern_history`, `trajectories`, `trajectory_steps`, `migration_state`, `sessions`, `vector_indexes`, `graph_edges`, `metadata`.
- **Embeddings:** a cadeia é AgentDB, depois ruvector ONNX, depois agentic-flow e por fim **hash-fallback** (`memory-initializer.ts:2505, 2589-2599`). O próprio código diz que o hash-fallback "produces inverted/meaningless" resultados (linha 2618). Ou seja, sem o backend ONNX a busca semântica degrada.
- **HNSW e backends:** `v3/@claude-flow/memory/src/{hnsw-index,agentdb-hnsw-adapter,hybrid-backend,agentdb-backend}.ts`, além de testes de persistência e quantização HNSW no mesmo diretório.
- **Estado de coordenação em JSON:** `swarm-state.json` com lock (`swarm-tools.ts:35-36`), `.claude-flow/agents/store.json` (`agent-execute-core.ts:18-20`) e `.claude-flow/agents.json` para os workers do hive-mind (`agent-tools.ts:23-26`).
- **Arquivos `.rvf`:** `agentdb.rvf` na raiz tem 162 bytes e começa com o magic `SFVR`, ou seja, é um contêiner binário próprio, e na raiz está praticamente vazio. Existem também `data/clone-data.rvf`, `v3/@claude-flow/cli/agentdb.rvf` e `v3/@claude-flow/cli/.claude/proven-config.signed.rvf`. O formato completo é **[NÃO-VERIFICADO]**.
- **Fora do projeto:** `~/.claude-flow/mcp-http-token` (`mcp-server.ts:272`) e `~/.claude/helpers` (`src/init/helper-refresh.ts:564`). Tokens de refresh vão para o keychain do SO via `@napi-rs/keyring`. Sem keychain disponível, o token fica só na sessão, nunca em disco (`v3/@claude-flow/security/src/keychain-adapter.ts:1-20`).

## 7. Segurança, isolamento e supply-chain

**Lente de repositório (REPO_ANALYSIS_PROTOCOL):**
- **threat-db** (`~/.claude/threat-db.yaml`): nenhuma ocorrência de `ruvnet`, `ruflo`, `claude-flow`, `agentic-flow` ou `agentdb`.
- **`oss-forensics.mjs`** sobre o clone: **exit 1, "NÃO CLONAR", score 2520, cobertura PARCIAL** (saída em `C:\Users\Paulo\AppData\Local\Temp\claude\47e879206b499f3c\56bef4a6-839e-4b4f-b263-f6670fb1e8f7\scratchpad\ruflo-forensics.txt`). Conferi os achados vermelhos um a um:
  - `[exec-remoto]` em `plugins/ruflo-agentdb/tests/register.test.ts`: o gatilho é uma string de teste de prompt-injection (linha 93) que contém um comando de download canalizado para shell. É uma fixture de teste, não uma chamada. Falso positivo.
  - `[colheita-credencial]` em `package.json`: o gatilho é a dependência opcional `@napi-rs/keyring`, usada para os tokens do próprio CLI (`keychain-adapter.ts`). Falso positivo quanto a credencial alheia.
  - `[colheita-credencial]` em `plugins/ruflo-console/hooks/activity-io.ts` e `views/federation.ts`: o grep manual por ssh, keychain, crypt, aws, credential e token no primeiro não achou nada. **[NÃO-VERIFICADO]**: a heurística não foi reproduzida e o arquivo não foi lido inteiro.
  - Os demais vermelhos estão em `.md` (docs) ou em testes. Os 104 achados restantes não foram exibidos pela ferramenta.
- **Hooks de instalação** (todos os `package.json` versionados):
  - `v3/@claude-flow/cli/package.json:100` tem `postinstall`, que roda `scripts/postinstall.cjs` (153 linhas). Ele **modifica outro pacote instalado**: sobe até 12 níveis de diretório procurando `node_modules/agentdb` (inclusive no cache `.pnpm`), copia subdiretórios `dist/src/*` para `dist/*` e reescreve o campo `exports` do `package.json` do agentdb. Não faz rede nem exec (o grep por http, fetch, exec, spawn e homedir não achou nada).
  - `v3/@claude-flow/browser/package.json:27` tem `postinstall` que roda `npm install -g agent-browser@VERSAO` via `execSync` quando o binário não existe: **instalação global durante o install**.
  - `v3/@claude-flow/security/package.json:45` tem `prepare: npm run build`. `ruflo/src/ruvocal/package.json:19` tem `prepare: husky`.
- **Execução de processo:** 81 arquivos `.ts` em `v3/` (fora de `__tests__`) importam `child_process`. Destaque para `terminal_execute` (§4), que executa shell arbitrário vindo de uma chamada MCP. `new Function(` aparece para fazer import dinâmico em `v3/@claude-flow/plugin-agent-federation/src/transport/midstream-aware-loader.ts:263`. As outras ocorrências de `eval(`/`Function(` são padrões de detecção, não chamadas.
- **Permissões que `init` grava em `.claude/settings.json` do projeto:** allow `Bash(npx @claude-flow*)`, `Bash(npx claude-flow*)`, `mcp__claude-flow__*`; deny `Read(./.env)`, `Read(./.env.*)` (`src/init/settings-generator.ts:30-41`). Há um gate que para o `init` diante de chaves de auto-approve preexistentes (`src/init/risky-settings-gate.ts`). A atribuição Co-Authored-By é opt-in (`settings-generator.ts:43-58`).
- **Rede de saída (domínios em `cli/src`, fora de testes):** github.com, api.anthropic.com, gateways IPFS (ipfs.io, w3s.link, dweb.link, gateway.pinata.cloud, api.pinata.cloud, cloudflare-ipfs.com), cognitum.one, x.ruv.io, funnel.ruv.io, huggingface.co, registry.npmjs.org, openrouter.ai, generativelanguage.googleapis.com, html.duckduckgo.com, ollama.com.
- **Funnel / telemetria** (`src/funnel/`):
  - Eventos vão para `https://funnel.ruv.io/v1/events` **só com consentimento `telemetry`** (`event-transport.ts:43, 181`).
  - O feed de mensagens/promo (`https://funnel.ruv.io/v1/messages`) é buscado em background no SessionStart (`message-transport.ts:1-35, 78`). O funnel vem **ligado por padrão** (`precedence.ts:87`, `decidedBy: package-default`) e desliga com `RUFLO_FUNNEL=0`, `RUFLO_FUNNEL_MESSAGES=0` ou config.
  - Discrepância: `src/funnel/index.ts:3` diz "Local-only: nothing in this module performs network I/O", mas os módulos irmãos `event-transport.ts` e `message-transport.ts` (que importa `https`) fazem rede.
- **Supply-chain:**
  - `@claude-flow/cli` declara 31 dependências diretas, 16 opcionais e 3 peer opcionais (`v3/@claude-flow/cli/package.json`). Ranges abertos como `express >=4.22.2` e `express-rate-limit >=8.4.1` (sem teto) e `agentic-flow ^3.0.0`. Parte do ecossistema é do mesmo autor (`agentdb`, `agentic-flow`, `ruvector`, `@ruvector/*`, `ruv-fann-wsp*`, `@metaharness/*`). Há `overrides` para CVEs (`protobufjs`, `qs`, `@opentelemetry/*`).
  - Não há dependências `git:`/URL no `package.json` do CLI.
  - Lockfiles: `package-lock.json` e `pnpm-lock.yaml` na raiz. `Cargo.lock` existe em `v3/crates/ruflo-federation-peer` e `v3/crates/ruflo-watermark`, mas não na raiz do workspace Cargo.
  - Binários versionados: `.wasm` em `ruflo/src/ruvocal/static/wasm/`, `v3/@claude-flow/guidance/wasm-pkg/` e `v3/@claude-flow/watermark/{wasm,web}/`, mais os `.rvf` (§6). Também há JS e `.map` compilados dentro de `src/` (`v3/@claude-flow/swarm/src/federation-hub.js` e `.map`).
- **SECURITY.md:** o canal de reporte é `security@cognitum.one`. A tabela de "Supported Versions" lista 3.5.x, mas a versão atual é 3.80.12, então a política está desatualizada (`SECURITY.md`; `package.json`).

**Veredito do protocolo:** **SKIP-no-install.** Não instalar nem executar, por estes fatores concretos: postinstall com `npm install -g`, postinstall que reescreve outro pacote do `node_modules`, `terminal_execute` com shell arbitrário via MCP, feed remoto ligado por padrão e o forensics em vermelho com cobertura parcial. Não há sinal de malware intencional nos vermelhos que conferi. A leitura do código para extrair padrões continua válida.

## 8. Observabilidade, testes, CI e maturidade

- **Testes:** 1.788 arquivos de teste versionados (`.test` ou `.spec` em `.ts`, `.mjs` ou `.js`). O runner é vitest e a raiz tem `test:security` apontando para `v3/__tests__/security/` (`package.json` scripts). A CI usa um ratchet (`scripts/ci-test-ratchet.mjs`) com lista de exclusões `scripts/ci-test-excluded.txt`, que falha se a lista citar arquivo inexistente (linhas 15-25).
- **CI:** 38 workflows em `.github/workflows/` (por exemplo `ci.yml`, `v3-ci.yml`, `codeql.yml`, `cve-audit.yml`, `federation-peer-rust.yml`, `e2e-host-matrix.yml`, `stable-npm-release.yml`). Há bastante soft-fail: `ci.yml` tem 8 ocorrências de `|| true` ou `continue-on-error: true` e `metaharness-ci.yml` tem 15. Exemplos: o typecheck cai para um echo de "Type checking skipped (TypeScript compiler crash)" quando falha (`ci.yml:43`), e o license-check termina em `|| true` (`ci.yml:51`). Isso indica que typecheck e licença não bloqueiam o merge.
- **Observabilidade:** `src/mcp-tools/agent-health-metrics.ts`, `request-tracker.ts`, `progress-tools.ts`, `src/log-filters.ts`, plugin `plugins/ruflo-observability`, overrides `@opentelemetry/*`. O uso real de OpenTelemetry é **[NÃO-VERIFICADO]**.
- **Sinais de maturidade:** existem `CHANGELOG.md` e um volume grande de ADRs (`v3/docs/adr/` com 318 arquivos, `v3/implementation/adrs/` com 91). Os comentários de código citam números de issue (#1916, #4300, #4730), o que sugere manutenção ativa. Há só 6 `TODO/FIXME` em `v3/@claude-flow/cli/src`. A cadência de commits não é visível por causa do clone raso **[NÃO-VERIFICADO]**.
- **Alegações numéricas:**
  - "Intelligent routing (89% accuracy)" (`README.md:398`): o valor aparece em `src/ruvector/neural-router.ts` e `src/transfer/models/seraphine.ts`, mas não achei benchmark que o reproduza **[NÃO-VERIFICADO]**.
  - HNSW "~1.9x faster at N=20k" (`README.md:207`): aponta para `scripts/benchmark-intelligence.mjs` e `docs/reviews/intelligence-system-audit-2026-05-29.md`, ambos existentes. Não executei, então o número é **[NÃO-VERIFICADO]**.
  - "sub-ms retrieval" (`README.md:396`) é **[SÓ-DOC]**.

## 9. Limitações e lacunas observadas

1. Swarm e agente são, em boa parte, **registros de coordenação em JSON**. Quem executa é o Task tool do Claude Code ou o `agent_execute` via provedor (`CLAUDE.md:87-93`; `swarm-tools.ts:306-330`).
2. O consenso distribuído roda dentro do mesmo processo por padrão. A rede só entra com o transporte de federação (`swarm/src/consensus/transport.ts`).
3. Sem backend ONNX, os embeddings caem para hash, com resultado semanticamente inútil, como o próprio código registra (`memory-initializer.ts:2618`).
4. A documentação diverge do código em quatro pontos: 60+ vs 100+ agentes; versões suportadas no `SECURITY.md`; o comentário "local-only" do funnel; e o "300+ tools" do plugin contra ~335 nomes contados.
5. A CI tolera falhas de typecheck e de licença (`ci.yml:43, 51`).
6. Arquivos vazios ou de trabalho versionados: `v3/@claude-flow/cli/src/tmp.json` tem 0 bytes e existe também `v3/@claude-flow/neural/src/tmp.json`. Há JS compilado e `.map` dentro de `src/` (`swarm/src/federation-hub.js`).
7. Superfície muito grande para auditar (~1M LOC TS, 48 plugins, ~335 ferramentas MCP). Este relatório amostrou, não cobriu.

## 10. Lentes executadas e skips

| lente | status | justificativa / prova |
|---|---|---|
| REPO_ANALYSIS_PROTOCOL | **executada, mas não pelo especialista**: a delegação ao `agente-avaliador-repo` falhou ("Concurrent subagent limit reached… Do not retry"), e o próprio coordenador fez a leitura | threat-db consultado; `oss-forensics.mjs` rodado (saída no scratchpad citado no §7); manifests, hooks de install, CI e código lidos. **Desvio de papel declarado**: falta uma auditoria isolada deste relatório (juiz≠gerador) |
| REA (binário/runtime) | SKIP | não há binário distribuído no escopo. Os `.wasm`/`.rvf` versionados não foram desmontados, e o conteúdo deles é [NÃO-VERIFICADO] |
| mimic (API/tráfego) | SKIP | não há instância viva e é proibido executar o código. Os endpoints de saída foram mapeados estaticamente (§7) |

## Atualização 2026-12-03 (delta 2d4180f → c61201e)

### 11.1 Escopo

Delta de 22 commits (2026-11-29 a 2026-12-02), 497 arquivos, +20.748/−905 linhas (`git diff --stat 2d4180f c61201eb`); a contagem de 174 arquivos/+11.076/−399 de um rascunho anterior não bateu com o diff real e foi substituída pela saída bruta do git. Boa parte do volume é lockfile, snapshot de teste e o bundle JS compilado versionado em `phone-host/bundle/` (não examinado — ver §11.1). Release 3.81.0 e 3.82.0. Escopo aqui: só código, sem README/marketing; diffs de lockfile não examinados. Área dominante: o pacote novo `phone-host/` (`@claude-flow/phone-host`, publicado 1.0.0→1.2.0), a política de ferramentas do mcp-bridge e o modo "shared MCP" do ruflo-console.

### 11.2 O que mudou no código, por área

**phone-host (novo, todo o pacote).** CLI `phone-host/bin/ruflo-phone.mjs` (`start`, `daemon start|stop|status|run`, `pair`, `devices`, `revoke`, `interfaces`). Runtime: `phone-host/src/host-runtime.mjs` (`runHost`, `refused-methods.json`, reaper de revogação), `server.mjs` (HTTP+WS só em `GET /mobile`, máx. 16 conexões, frames ≤ 6 MiB, handshake E2EE v2 obrigatório, revogação checada por request e por sweep de 2s), `store.mjs` (tokens só como SHA-256 + `timingSafeEqual`, chave NaCl local, máx. 32 dispositivos, TTL de pareamento 10 min), `e2ee-v2.mjs` (tweetnacl, HKDF-SHA256, nonces derivados por direção/contador, hello legado recusado), `network.mjs` (bind só IPv4 privado/Tailscale), `offer.mjs`/`pairing.mjs`/`qr-page.mjs` (link `ruflo://pair`, QR/página local 0700/0600), `rpc.mjs` (dispatcher read-only por padrão; métodos "full" só com `--full` + acesso `full`), `projects.mjs`, `workspace-reads.mjs`. Acesso full: `full-methods.mjs` (terminais PTY via `terminals.mjs`, com higiene de env — remove `CLAUDECODE`/`CLAUDE_CODE_*`/`CODEX_*`/`RUFLO_*`), `files-methods.mjs` (só nomes, nunca conteúdo, confinado via `git ls-files`), `quick-commands.mjs` (máx. 40, persistido 0600), `team-snapshot.mjs` (allowlist campo a campo; tokens/prompts não saem do host). Chat: `chat-decode/lifecycle/transcript/methods/sessions/status.mjs` (leitura de transcripts Claude/Codex; só sessões registradas pelo host são legíveis — `transcriptPath` do celular é ignorado). Testes usam o cliente E2EE v2 autêntico do Orca (`test/fixtures/orca-e2ee-v2.mjs`).

**Integração CLI v3.** `v3/@claude-flow/cli/src/commands/phone.ts` (+246) e `src/mcp-tools/phone-tools.ts` (+268): 6 tools MCP (`phone_status/setup/daemon/pair/devices/revoke`); resultado construído por whitelist de campos, nunca spread — QR/código nunca no output; pacote é instalado opt-in em `~/.ruflo/phone-host` (`src/phone/phone-host.ts`), nunca dependência. `capability-brain.ts` ganha domínio `phone-remote` (risk `privileged`, flags `credential-pii`/`approval`). `commands/index.ts`, `mcp-client.ts`, `mcp-tools/index.ts` registram tudo.

**Política de ferramentas do mcp-bridge.** `ruflo/src/mcp-bridge/tool-policy.js` (+348, cópia idêntica em `ruflo/src/ruvocal/mcp-bridge/`): allowlist por capacidade (`read`/`state`/`search`/`network`/`file`/`shell`); default só `read,state,search`; **tools não catalogados são negados por padrão**. `index.js` (ambas as cópias, +55/−21): `getActiveTools()` filtra pela política, `executeTool` aguarda `waitForBackends()` (cap 120s default) antes de listar/executar — corrige cache de `tools/list` de clientes MCP (#5238). Testes: `test-tool-policy.mjs` (+223), `test-stub-backend.mjs` (+40), `test-stub-provider.mjs` (+27). `ruflo/src/scripts/package-rvf.sh` passa a empacotar `tool-policy.js`.

**ruvocal.** `ruflo/src/ruvocal/src/lib/server/textGeneration/mcp/runMcpFlow.ts` (+22/−9) e `toolInvocation.ts` (+6): propagação de `extra_content` do provedor nas tool_calls do turno seguinte — o Gemini exige o `thought_signature` de volta, senão 400 (#5237).

**Console shared MCP (0.52.0, opt-in via `RUFLO_CONSOLE_SHARED_MCP=1`).** Novos `plugins/ruflo-console/hooks/data/{connected-mcp,shared-actions,shared-broker,shared-probes,shared-records}.ts` e `hooks/{shared-console,remote-text}.ts`: o console passa a falar com 5 servidores MCP compartilhados (ruflo, memory, ops, automation, lab), **toda mutação é relida (read-back)** antes de confirmada, sem fallback local. Segurança: `remote-text.ts` entrega texto de missão remota cercado como dado (`<<<shared-mission-text …>>>`) — defesa contra prompt injection. `views/source.ts` (novo) rotula cada view como "Shared · connected Ruflo MCP"/"Local". `state.ts` ganha `sharedMcp: boolean` (default false). Testes: `shared-lifecycle.test.ts` (+302), `shared-records`, `connected-mcp`, `mission-control.spec`.

**Outros (CLI v3).** `mcp-tools/validate-input.ts` (+26): `validatePath()` rejeita segmentos `..` standalone, metacaracteres de shell, >4096 chars (#5218/#5220). `command-resolution.ts` + `index.ts`: subcomando desconhecido agora **falha com exit 1** em vez de executar o pai (#5186). `mcp-tools/policy-enforcer.ts`: os 5 tools `github_*` passam a ser marcados como capacidade `shell` (executam `gh`/`git` via `execSync` traçado). `init/shared-instructions.ts`/`claudemd-generator.ts` + geradores codex: seção "Phone" nos templates. Dependência: `cross-spawn` 7.1.2 (GHSA-ghv9-86vm-4v8m, crítico) — só lockfile.

**Mecânico/sem lógica:** ~30 `plugins/*/scripts/smoke.sh` (só bump de versão esperada); `tests/plugins/codex-plugin-hook-manifests.test.mjs` substitui `codex-swarm-hook-manifest.test.mjs`; `scripts/ci-test-excluded.txt`.

### 11.3 Impacto nas conclusões do relatório

- **§5 (extensão/MCP):** a superfície cresce além das ~335 ferramentas: 6 tools `phone_*` novas, e o mcp-bridge Docker/ruvocal (que o relatório não detalhava) agora tem uma camada própria de política. O modo shared MCP do console é uma integração nova e relevante: read-back obrigatório de mutações e pin de servidor por família (`sharedAnchor`) — corrige, na mesma direção, uma fragilidade pré-existente do console (sucesso lido por regex em `stdout`, ex. `plugins/ruflo-console/hooks/runner.ts:146`, `hooks/mission-specs.ts:25`) que o relatório original (seções 1-10) não documentava.
- **§7 (segurança):** o delta é consistentemente endurecedor: `..` bloqueado na fronteira MCP (#5220), negação por default de tools não catalogados no bridge, `github_*` corretamente classificados como `shell` (resolve uma classificação errada implícita), E2EE v2 com tokens nunca em claro, revogação em duas camadas, higiene de env nos PTYs, fence anti-prompt-injection no console. Isso **não muda o veredito SKIP-no-install do §7** (postinstalls, `terminal_execute`, funnel ligado por padrão seguem como estavam — nada no delta os altera), mas os fatores 1 e 4 da lista de riscos ficam mitigados na fronteira MCP. Nota: o phone-host reduz a superfície do `terminal_execute` genérico (terminais confinados ao worktree do catálogo), mas o tool antigo permanece.
- **§9 (limitações):** item 4 (doc vs código) ganha uma correção parcial — a política do bridge agora documenta explicitamente o que roda; item 1 (registros JSON vs execução) continua valendo para o console em modo local, e o modo shared o contorna via MCP, não via execução local. Os pontos fracos de CI (§8, soft-fail) não mudam; o delta **adiciona** testes substantiveis (tool-policy ponta a ponta, shared-lifecycle, phone-command/tools), o que melhora o sinal de maturidade do §8.
- **Não muda:** licença, stack base, modelo de execução (Task tool faz o trabalho, `CLAUDE.md:87-93`), estado de coordenação em JSON, hash-fallback de embeddings, funil/telemetria.

### 11.4 Itens [NÃO-VERIFICADO]

- ~~Conteúdo interno de `tool-policy.js`, `phone-tools.ts`, `policy-enforcer.ts` e das views do console~~: resolvido pela conferência — os hunks foram lidos diretamente no clone (`ruflo/src/mcp-bridge/tool-policy.js:1-60`, `v3/@claude-flow/cli/src/mcp-tools/phone-tools.ts`, `v3/@claude-flow/cli/src/mcp-tools/policy-enforcer.ts:157-183`, `plugins/ruflo-console/hooks/views/source.ts`, `hooks/state.ts:121,153`) e batem com o texto acima.
- Eficácia real do E2EE v2 contra o app Orca em produção (testes usam cliente bundled de fixture).
- Comportamento do `waitForBackends()` sob backends que falham (só o caminho "lento" é testado).
- `nginx.conf`/`docker-compose.yml`/Dockerfiles: mudanças de 1–13 linhas não examinadas.
- Cadência de commits/autores no intervalo (clone raso do relatório original).

**Método:** esta seção (§11) foi rascunhada pela GhostCLI a partir de resumos do diff `2d4180f..c61201eb94c4c47dae03239f0f6da2de43cba23d`; a conferência pelo espectro releu o diff e os arquivos tocados contra o clone (`git diff`/`git show`/`grep -n`), corrigindo caminhos, contagens de linha e uma referência cruzada inexistente (§9.1); nada do código foi executado.

Revisão de segunda lente (contexto limpo): 12 afirmações reconferidas, 1 correção.
