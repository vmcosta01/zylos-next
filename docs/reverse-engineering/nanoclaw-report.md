# NanoClaw: relatório factual de engenharia reversa (lente de repositório)

> Alvo: `github.com/nanocoai/nanoclaw` (pedido como `nanocoai/nanoclaw`; `git remote -v` confirma `https://github.com/nanocoai/nanoclaw.git` e o `package.json` declara `"name": "nanoclaw"`; não há redirecionamento nem divergência de nome) @ `2867883a4b4b09f72614a620318d213542c50c50` (commit de 2026-12-01 00:39:28 +0100, "agent-images: v2026.11.0 -> v2026.11.0-20261130T0209 (#4592)").
> Clone lido: `C:/Users/<usuario>/espectro-repos/nanoclaw` (clone raso, somente leitura; nenhum código, build, teste ou script do alvo foi executado).
> Os caminhos abaixo são relativos à raiz do clone. "(só doc)" quer dizer que a afirmação vem de README/doc/CHANGELOG/SKILL.md e não foi conferida no código que a implementa. `[NÃO-VERIFICADO]` quer dizer que não foi conferida.
> Escopo: só descrição. Não há comparação com nenhum outro sistema.

## 1. Identificação

| item | valor | fonte |
|---|---|---|
| Nome | NanoClaw, "Personal AI assistant. Lightweight, secure, customizable." | `package.json` (`description`) |
| Versão | 2026.11.0 (lançada 2026-11-20 segundo o changelog); agent-runner do container `1.0.0` | `package.json`, `CHANGELOG.md` (seção `[2026.11.0]`), `container/agent-runner/package.json` |
| Licença | MIT, "Copyright (c) 2026 Gavriel" | `LICENSE` |
| Geração | "NanoClaw v2, a ground-up rewrite"; não mescla com instalações v1, que migram por `migrate-v2.sh` | `CLAUDE.md` (banner inicial), `migrate-v2.sh`, `setup/migrate-v2/` |
| Linguagens | TypeScript (host Node e agent-runner Bun), shell (instaladores), Go (3 arquivos) | `git ls-files` (medido) |
| Tamanho | 1404 arquivos versionados: 1015 `.ts`, 191 `.md`, 49 `.json`, 39 `.sh`, 22 `.js`, 17 `.yml`. Por diretório: `src` 451, `.claude` 382, `setup` 211, `container` 163, `scripts` 72, `docs` 40, `.github` 20 | `git ls-files` (medido) |
| LOC | `src/` ≈39,7 mil linhas de código não-teste e ≈49,1 mil de teste; `container/agent-runner/src/` ≈9,3 mil não-teste; `setup/` ≈19,9 mil não-teste | `git ls-files <dir> \| grep .ts \| xargs cat \| wc -l` (medido) |
| Instruções para agentes | `AGENTS.md` contém só o texto `CLAUDE.md` (aponta para ele); `CLAUDE.md` tem ≈34 KB | `AGENTS.md`, `CLAUDE.md` |
| Histórico | clone raso (1 commit); cadência não medível pelo git. `CHANGELOG.md` tem 522 linhas (medido) | `git log`, `CHANGELOG.md` |

## 2. Propósito e público

- Assistente pessoal de IA que roda agentes em containers Linux próprios, num código "small enough to understand: one host process and no microservices of its own" (só doc: `README.md`, linha 38).
- Público: um operador individual que instala uma cópia (fork) e a personaliza alterando código por meio de skills executadas por um agente de codificação (só doc: `README.md`, `CONTRIBUTING.md`, `docs/customizing.md`).
- A instalação e a recuperação de falhas do setup usam o Claude Code como apoio: `setup/lib/claude-assist.ts` roda `claude -p` em sessão somente leitura (Read/Grep/Glob, `--permission-mode dontAsk`) para sugerir um comando quando um passo falha; `setup/lib/claude-handoff.ts` passa o terminal para uma sessão interativa do `claude` quando o fluxo precisa de algo que o assistente de setup não automatiza. Ambos exigem consentimento ou ação do usuário (comentários de cabeçalho dos dois arquivos).

## 3. Arquitetura e stack

- **Host**: um único processo Node (>=22, `engines` em `package.json`), entrada `src/index.ts`. Dependências de runtime do host: `better-sqlite3` 13.2.0, `chat` 4.41.1 (Chat SDK), `cron-parser`, `@clack/prompts`, `yaml`, `kleur` (`package.json`).
- **Agent-runner** (dentro do container): Bun, `container/agent-runner/src/index.ts` e `poll-loop.ts`; dependências `@anthropic-ai/claude-agent-sdk`, `@anthropic-ai/sdk`, `@modelcontextprotocol/sdk`, `zod` (`container/agent-runner/package.json`). O código do runner é montado somente leitura e compartilhado, não copiado por grupo (`CLAUDE.md`, linha de `src/group-init.ts` em "Key Files").
- **Imagem**: `container/Dockerfile` parte de `node:22.23.5-slim` fixado por digest, instala Chromium (para `agent-browser`/Playwright), Bun por versão verificada, e roda como `USER node`; `ncl` dentro do container é um wrapper `bun /app/src/cli/ncl.ts`. Opcionalmente o setup baixa uma imagem "hardened" pré-construída, fixada por digest em `agent-images.json`/`versions.json` (só doc para a recomendação: `docs/hardened-image.md`).
- **Driver de sessão**: seam `src/drivers/`; o único driver embutido é `docker` (`src/drivers/docker-driver.ts`; `src/container-runtime.ts` define `CONTAINER_RUNTIME_BIN = 'docker'`). Um container de agente por sessão (`src/container-runner.ts`).
- **Modelo de entidades** (central): `users`, `user_roles` (owner/admin, global ou por agent group), `agent_group_members`, `user_dms`, `agent_groups`, `messaging_groups`, `messaging_group_agents` (fiação com `session_mode`, `engage_mode` etc.), `sessions` (`CLAUDE.md`, "Entity Model"; tabelas criadas em `src/db/migrations/001-initial.ts` e `src/db/schema.ts`; 26 arquivos não-teste em `src/db/migrations/`, medido).
- **Fluxo de mensagem**: adaptador de canal → `src/router.ts` (messaging group → agent group → sessão) → grava no `inbound.db` da sessão e acorda o container → o runner faz polling do DB, chama o agente, grava no `outbound.db` → `src/delivery.ts` faz polling do `outbound.db` e entrega pelo adaptador (`CLAUDE.md`, "Quick Context"; arquivos citados existem).
- **Divisão em dois DBs por sessão**: `data/v2-sessions/<agent_group_id>/<session_id>/inbound.db` e `outbound.db` (`src/mailbox/sqlite/paths.ts`). Tabelas `messages_in`, `delivered`, `destinations`, `session_routing` (host escreve) e `messages_out`, `processing_ack`, `session_state`, `container_state` (container escreve) (`src/mailbox/sqlite/schema.ts`). Os DBs de sessão usam `journal_mode = DELETE` (`src/mailbox/sqlite/session-db.ts`); o central usa WAL (`src/db/compose.ts`). Host usa `seq` par (`src/mailbox/sqlite/session-db.ts`, comentário "Next even seq number for host-owned inbound.db"); o `seq` ímpar do container e o "exatamente um escritor por arquivo" vêm do `CLAUDE.md` [NÃO-VERIFICADO] no runner. Heartbeat é toque de arquivo em `/workspace/.heartbeat`, configurável por `NANOCLAW_HEARTBEAT_PATH` (`container/agent-runner/src/heartbeat.ts`).
- **Seam de mailbox**: `AgentMailbox` em `src/mailbox/`, realização SQLite em `src/mailbox/sqlite/`, espelhada em `container/agent-runner/src/mailbox/`; o modelo é copiado host→runner e conferido por `cmp` nos scripts `mailbox-model:generate`/`:check` (`package.json`).
- **Sweep**: piso de ressincronização de 60 s com fila por chave (`src/host-sweep.ts`, `src/reconcile-session.ts`, `src/reconcile-queue.ts`; período citado de `CLAUDE.md` [NÃO-VERIFICADO] no código).

## 4. Funcionalidades principais

- **Canais**: o tronco só traz o canal `cli` (terminal local) — `src/channels/index.ts` importa apenas `./cli.js`. Os demais são skills que copiam o adaptador do branch `channels`: há skills `add-` para Discord, Slack, Teams, Telegram, WhatsApp (Baileys) e WhatsApp Cloud, Signal, iMessage, Matrix, Mattermost, Webex, WeChat, DeltaChat, Google Chat, Emacs, Dial (SMS e voz) e Resend (e-mail) (`.claude/skills/add-*/`; descrição em cada `SKILL.md`, só doc quanto ao adaptador, que não está no tronco).
- **Bridge Chat SDK**: `src/channels/chat-sdk-bridge.ts` liga adaptadores do pacote `chat` ao roteador; servidor HTTP de webhooks em `127.0.0.1:3000` por padrão, rotas `/webhook/<adaptador>` e rotas brutas para módulos (`src/webhook-server.ts`, `src/config.ts` `WEBHOOK_HOST`/`WEBHOOK_PORT`).
- **Ferramentas MCP do agente** (servidor MCP `nanoclaw` no runner): `send_message`, `send_file`, `edit_message`, `add_reaction`, `ask_user_question`, `send_card`, `create_agent`, `install_packages`, `add_mcp_server` (`container/agent-runner/src/mcp-tools/*.ts`, campos `name:`).
- **Tarefas agendadas** recorrentes por expressão cron: cada sweep re-arma a próxima ocorrência de forma atômica (`src/modules/scheduling/recurrence.ts`, `cron-parser`); gestão via `ncl tasks` (list/create/pause/resume/run etc.) (`CLAUDE.md`, tabela do `ncl`; `src/cli/resources/`).
- **Criação de agentes a partir de templates**: `src/templates/` (manifest, library, local-dir, plugin-dir, mcp, skills, tasks, restamp, create-agent) e ferramenta `create_agent`; o changelog anuncia "Agents can create other agents from templates" e uma biblioteca pública (só doc para a biblioteca: `CHANGELOG.md`, 2026.11.0).
- **Contexto entre sessões**: eco de mensagens da mesma conversa para sessões irmãs (limitado ao "hot set") e semeadura de sessões novas/ociosas; `ncl sessions history` para recuperação completa (`src/modules/cross-session-context/index.ts`).
- **Navegador**: skill de container `agent-browser` com Chromium na imagem (`container/skills/agent-browser/`, `container/Dockerfile`).
- **Provedores de agente**: Claude embutido (`src/providers/claude.ts`, `container/agent-runner/src/providers/claude.ts`); Codex (app-server da OpenAI) e OpenCode entram por skills com `payload/` (`.claude/skills/add-codex/`, `.claude/skills/add-opencode/`); há skill para apontar um grupo a um modelo Ollama local via variáveis de ambiente (`.claude/skills/add-ollama-provider/SKILL.md`, só doc).
- **Painel**: não há UI no tronco, mas existe a skill opcional `add-dashboard`, que instala o pacote npm `@nanoco/nanoclaw-dashboard` e um "pusher" de snapshots JSON (a cada 60 s) e logs (a cada 2 s) (só doc: `.claude/skills/add-dashboard/SKILL.md`). O gateway Iron traz um console web próprio (só doc: `.claude/skills/add-iron-proxy/SKILL.md`).

## 5. Modelo de extensão, integrações e APIs expostas

- **Skills que alteram o código do fork**: 54 diretórios em `.claude/skills/` (medido). Quatro tipos declarados: instalação de canal/provedor, utilitárias, instalação de gateway e operacionais, mais skills de container (`CLAUDE.md`, "Skills"). Canais vêm do branch `channels`; provedores e gateways trazem a implementação no `payload/` da própria skill, no `main` (`CLAUDE.md`; exemplo `.claude/skills/add-codex/payload/`). Muitas skills têm `REMOVE.md` para desinstalação (ex.: `.claude/skills/add-whatsapp/REMOVE.md`).
- **Diretivas `nc:` dentro do SKILL.md**: blocos de código cuja info-string começa com `nc:` são lidos por um parser; a prosa ao lado é o "piso" para o agente ("two readers, one document") (`scripts/skill-directives.ts`). Aplicador determinístico, idempotente e com journal em `scripts/skill-apply.ts`; lint de política em `scripts/skill-policy.ts`. Frequência nas skills: `nc:run` 206, `nc:prompt` 82, `nc:operator` 47, `nc:append` 44, `nc:copy` 30, `nc:dep` 23, `nc:env-set` 21, `nc:json-merge` 3 (grep, medido).
- **Registros por "barrel" de importação**: módulos (`src/modules/index.ts`), canais (`src/channels/index.ts`), drivers (`src/drivers/installed.ts`) e gateways (`src/gateway-providers/installed.ts`) se registram por import com efeito colateral; skills acrescentam uma linha de import.
- **Admin CLI `ncl`**: CRUD sobre o DB central (groups, messaging-groups, wirings, users, roles, members, destinations, sessions, tasks, user-dms). No host fala por socket Unix `data/ncl.sock` (`src/cli/socket-server.ts`, `net.createServer`); dentro do container usa o transporte pelo DB de sessão (`container/agent-runner/src/cli/ncl.ts`).
- **MCP**: o runner expõe o servidor MCP `nanoclaw` ao agente (`container/agent-runner/src/mcp-tools/server.ts`); servidores MCP extras por grupo via `ncl groups config add-mcp-server` ou pela ferramenta `add_mcp_server` sujeita a aprovação (`src/modules/self-mod/index.ts`). `.mcp.json` do repositório está vazio (`"mcpServers": {}`).
- **Gateway de credenciais**: o tronco traz só o seam (`src/gateway-providers/`); um gateway por cópia é instalado por `/add-onecli` ou `/add-iron-proxy`. Sem nenhum registrado, `configuredGatewayProviderKind()` lança "No gateway provider is registered in this build" (`src/gateway-providers/index.ts`). A injeção de segredos na fronteira de rede é feita pelo gateway, não pelo NanoClaw (só doc: `CLAUDE.md`, "Secrets / Credentials / Gateways"; `docs/gateway-seam.md`).
- **A2A (protocolo)**: não encontrado. `grep -i "agent2agent|a2a-protocol|@a2a-js|.well-known/agent"` em `.ts/.js/.mjs` não retornou nada (medido). O módulo `agent-to-agent` é mensageria interna entre agent groups (§10).
- **Portal da comunidade**: cliente do serviço hospedado `https://portal.nanoclaw.dev` (identidade de instalação, chave de dispositivo, link "frame protocol v1") em `src/community-portal/index.ts`; o módulo `src/modules/community-portal/index.ts` fica inerte até o setup registrar a cópia (`data/community-portal.json`).
- **Migração de outros sistemas**: skills `migrate-from-openclaw`, `migrate-from-v1`, `migrate-slack-agents`, `migrate-memory` (`.claude/skills/`, só doc).

## 6. Estado, persistência e memória

- **DB central** SQLite `data/v2.db` (`src/config.ts`, `CENTRAL_DB_PATH`), acessado pelo seam assíncrono `DbDriver` (`src/db/driver.ts`, `src/db/driver-registry.ts`); tabelas de módulos em `src/modules/*/db/`.
- **DBs de sessão**: ver §3. Também guardam tarefas (`src/mailbox/sqlite/tasks.ts`).
- **Pastas por agent group**: `groups/<folder>/` com `instructions.prepend.md`, `memory/`, o documento de projeto composto (`CLAUDE.md` ou o arquivo do provedor) e `container.json`, os dois últimos reescritos a cada spawn (`src/config.ts` `GROUPS_DIR`; `src/project-doc-compose.ts`; descrição em `CLAUDE.md`, "Key Files"). Configuração de container por grupo migrou de `container.json` para a tabela `container_configs` (`src/db/container-configs.ts`, `src/backfill-container-configs.ts`).
- **Memória do agente**: arquivos Markdown, sem DB nem embeddings (só doc: `docs/memory.md`). No código: o runner cria a árvore em `/workspace/agent/memory` a partir de templates, de forma idempotente (`container/agent-runner/src/memory/scaffold.ts`, `templates/index.md`, `templates/system/definition.md`); `index.md` e `system/definition.md` são reinjetados no início, após `clear` e após compactação — não em `resume` —, com orçamento de 16 000 caracteres por arquivo e aviso de truncamento (`container/agent-runner/src/memory/session-hook.ts`, `context.ts`). "Host-side composers never read agent-controlled memory" (`context.ts`).
- **Memórias opcionais**: grafo via `mnemon` e wiki no padrão "LLM Wiki" por skills (`.claude/skills/add-mnemon/`, `.claude/skills/add-karpathy-llm-wiki/`; só doc).

## 7. Segurança, isolamento e supply-chain

- **Isolamento**: agentes em containers Docker que só veem o que é montado (só doc: `README.md`, "Secure by isolation"); imagem roda como `node` (`container/Dockerfile`).
- **Montagens extras**: exigem allowlist em `~/.config/nanoclaw/mount-allowlist.json`; sem o arquivo, montagens adicionais são bloqueadas; padrões bloqueados por padrão incluem `.ssh` e `.env`, e o casamento é por prefixo (então `.env` também rejeita `.envrc`) (`src/config.ts` `MOUNT_ALLOWLIST_PATH`, `src/modules/mount-security/index.ts` `DEFAULT_BLOCKED_PATTERNS`).
- **Anti-symlink no host**: `AnchoredDir` abre caminhos segmento a segmento com `O_NOFOLLOW`, porque o container pode trocar qualquer entrada por symlink a qualquer momento (`src/anchored-dir.ts`).
- **Egress lockdown**: rede Docker `--internal` sem rota para a internet, com o gateway como único salto; fail-fast se a rede não puder ser criada. **Desligado por padrão**: só ativa com `NANOCLAW_EGRESS_LOCKDOWN=true` (`src/egress-lockdown.ts`, `src/config.ts` comentário "Off by default").
- **Decisões privilegiadas**: `guard(action, input)` → allow | hold | deny, sem caminho fail-open para ação desconhecida; ações aprovadas são re-executadas carregando a linha de aprovação como concessão (`src/guard/guard.ts`, teste de conformidade `src/guard/conformance.test.ts`). Privilégio é por usuário (owner/admin em `user_roles`), resolvido por `canAccessAgentGroup` (`src/modules/permissions/access.ts`); gate de comandos admin no roteador consulta `user_roles` direto (`src/command-gate.ts`).
- **Automodificação com aprovação**: `install_packages` e `add_mcp_server` ficam em espera até um admin aprovar; aprovado, reconstrói a imagem, mata o container e agenda verificação (`src/modules/self-mod/index.ts`). Criação de agente por grupos não-globais também é retida para aprovação (`src/modules/agent-to-agent/index.ts`).
- **Aprovações do gateway**: fluxo humano central (`src/gateway-approval-coordinator.ts`); aprovadores = admins do grupo → admins globais → owners (só doc: `CLAUDE.md`, "Approvals").
- **Telemetria**: diagnósticos de setup e desinstalação enviados ao PostHog com id aleatório por instalação; `NANOCLAW_NO_DIAGNOSTICS=1` desliga (`setup/lib/diagnostics.ts`, `setup/lib/diagnostics.sh`; conteúdo enviado descrito em `README.md`, só doc).
- **Supply-chain**: `minimumReleaseAge: 4320` (3 dias) em `pnpm-workspace.yaml`, com `minReleaseAge=3d` de reserva em `.npmrc`; `onlyBuiltDependencies` restrito a esbuild, protobufjs e sharp (`pnpm-workspace.yaml`); `--frozen-lockfile` na CI (`.github/workflows/ci.yml`); pins de dependências das skills conferidos por `skill-pins:check` (`package.json`, `scripts/skill-pins.ts`); `.github/dependabot.yml`; imagem base e imagem do agente fixadas por digest (`container/Dockerfile`, `agent-images.json`). O changelog 2026.11.0 cita correção de "critical security hole" no banco do OneCLI (só doc: `CHANGELOG.md`).
- `.env.example` existe e tem 0 bytes (`ls -la`, medido).

## 8. Observabilidade, testes, CI e maturidade

- **Logs**: `src/log.ts`; setup com contrato de três níveis (linha de status, `logs/setup.log`, logs brutos por passo em `logs/setup-steps/`) (`nanoclaw.sh`, comentário de cabeçalho). Painel só via skill (§4).
- **Testes**: 492 arquivos `.test.ts` versionados — 198 em `src/`, 69 em `container/`, 132 em `setup/` + `scripts/` (medido). Vitest no host (`vitest.config.ts`, `vitest.skills.config.ts`), `bun test --isolate` no runner (`container/agent-runner/package.json`). Cobertura não medida; nenhum teste foi executado nesta análise.
- **CI** (8 workflows em `.github/workflows/`, medido): `ci.yml` (format, typecheck host e runner, Vitest em shards, testes do runner com Bun, `skill-pins`, job `gate`), `registry-skills.yml`, `release.yml`, `refresh-agent-image.yml`, `verify-agent-image.yml`, `signal-cli-release.yml`, `label-pr.yml`, `stale.yml`. Hook pre-commit do husky roda Prettier nos `.ts` staged (`.husky/pre-commit`).
- **Distribuição**: `nanoclaw.sh` (instala Node/pnpm e passa a `pnpm run setup:auto`), `setup.sh`, serviço launchd (macOS), systemd (Linux) ou `nohup` (Linux sem systemd, ex. WSL) (`nanoclaw.sh`, `launchd/`, `setup/service.ts`, `CLAUDE.md` "Development"). Desinstalação por cópia: `nanoclaw.sh --uninstall` (`uninstall.sh`, `setup/uninstall/` [NÃO-VERIFICADO] em detalhe).
- **Maturidade**: versionamento por data (2026.10.0, 2026.11.0), canais `stable`/`beta` para `/update-nanoclaw` (só doc: `CHANGELOG.md`); migrador v1→v2 dedicado (`migrate-v2.sh`, `setup/migrate-v2/`). Subprojeto `repo-tokens/` é uma GitHub Action que mede o tamanho do código em tokens para um badge (`repo-tokens/README.md`).

## 9. Limitações e lacunas observadas

- Sistemas suportados: macOS ou Linux; Windows só via WSL2 (só doc: `README.md`, linhas 202 e 239).
- Só Docker como runtime de container no tronco (`src/drivers/`, `src/container-runtime.ts`).
- O tronco não roda sem um gateway de credenciais instalado por skill (`src/gateway-providers/index.ts`); o egress lockdown, que torna o gateway o único caminho de rede, é opt-in (`src/config.ts`).
- Quase toda capacidade (canais, provedores alternativos, gateway, painel) vem por skills que alteram o código do fork; o fluxo pressupõe um agente de codificação (Claude Code) para aplicá-las (só doc: `README.md`, `docs/customizing.md`; aplicador determinístico parcial em `scripts/skill-apply.ts`).
- `docs/REQUIREMENTS.md` descreve "Global memory: Root `CLAUDE.md` ... only writable from 'main'" e `groups/CLAUDE.md`; no código v2, `groups/global` só aparece como resto de migração v1 (`src/group-folder.ts`). O documento parece desatualizado em relação ao v2 [NÃO-VERIFICADO] quanto ao restante do arquivo.
- Agent-runner preso ao Claude Agent SDK como provedor embutido; outros provedores só por skill (`container/agent-runner/package.json`, `container/agent-runner/src/providers/`).
- Sem app móvel nem UI web no tronco; o acesso remoto é pelos próprios apps de mensagem (§10).
- Não encontrados no repositório: números de benchmark, limites de memória/CPU documentados por padrão para os containers [NÃO-VERIFICADO] (não procurado em `src/drivers/docker-driver.ts` em detalhe).

## 10. Lentes executadas e skips

- **Lente executada**: só a de repositório (leitura estática do clone com Read/Grep/`git ls-files`/`wc`/`sed`/`head`/`ls`). Nenhum código, build, teste ou script do alvo foi executado. Lentes REA (binário/runtime) e mimic (tráfego) não executadas: fora do escopo pedido e exigiriam rodar o alvo.
- **Delegação**: a leitura foi feita diretamente pelo coordenador, sem subagentes, conforme o pedido.
- **Ponto de partida**: rascunho GhostCLI `docs/reverse-engineering/rascunhos-ghost/nanoclaw.md` (zylos-next), não conferido. Das ~32 afirmações dele, **13 foram corrigidas ou removidas**, e 5 citações à fonte inexistente "`RESUMO DO REPOSITÓRIO`" foram trocadas por arquivos reais ou medições. Exemplos:
  1. "O tráfego de saída é forçado por um bloqueio de rede (`--internal`)": é opt-in, desligado por padrão (`src/config.ts`, `NANOCLAW_EGRESS_LOCKDOWN`).
  2. "Não há dashboards de monitoramento nativos": não há no tronco, mas existe a skill `add-dashboard` e o console do Iron Proxy (`.claude/skills/add-dashboard/`, `.claude/skills/add-iron-proxy/`).
  3. "A memória global reside no arquivo de instruções da raiz": vem de `docs/REQUIREMENTS.md`, que descreve o modelo v1; no código v2 a memória é por grupo em `groups/<folder>/memory/` e `groups/global` só aparece na migração v1 (`src/group-folder.ts`). Removido como fato, registrado como lacuna de doc (§9).
  4. "Canais e provedores ... copiados de branches de registro": canais vêm do branch `channels`; provedores e gateways vêm do `payload/` da skill no `main` (`CLAUDE.md`; `.claude/skills/add-codex/payload/`).
  5. "Outras superfícies incluem e-mail via Resend, Emacs e Google Chat": são skills opcionais, não estão no tronco (`src/channels/index.ts` só importa `cli`).
  6. "Gateway de credenciais injeta chaves" apresentado como embutido: o tronco traz só o seam e recusa iniciar sem gateway instalado (`src/gateway-providers/index.ts`).
  7. "Alta cobertura de testes, centenas de arquivos": trocado por contagem medida (492) e removido o juízo "alta cobertura", que não foi medido.
  8. "Workflows cobrem ... dependabot": dependabot é `.github/dependabot.yml`, não workflow.
  9. Fontes trocadas: divisão de DB citada a `README_ja.md` → `CLAUDE.md` + `src/mailbox/sqlite/paths.ts`/`schema.ts`; WSL2 citado a `README_ja.md` → `README.md`.
  Também marcados (só doc) itens de filosofia vindos de `docs/REQUIREMENTS.md`/`README.md`.
- Acrescentado o que o rascunho não tinha: guard allow/hold/deny, automodificação com aprovação, `AnchoredDir` com `O_NOFOLLOW`, diretivas `nc:` e aplicador determinístico, ferramentas MCP do runner, memória reinjetada com orçamento de 16 000 caracteres, telemetria PostHog de setup com opt-out, gate de idade mínima de pacote (3 dias), portal da comunidade hospedado, `claude-assist`/`claude-handoff` no setup, ausência de A2A medida por grep.

## Funcionalidades marcantes

- **Dois SQLite por sessão como única superfície de IO host↔container**: `inbound.db` (host escreve) e `outbound.db` (container escreve), `journal_mode = DELETE` por visibilidade entre montagens, `seq` par no host; heartbeat por toque de arquivo (`src/mailbox/sqlite/paths.ts`, `schema.ts`, `session-db.ts`; `container/agent-runner/src/heartbeat.ts`).
- **SKILL.md com duas leituras**: prosa para o agente e blocos `nc:` (run/prompt/copy/append/dep/env-set/json-merge/operator) executados por um aplicador determinístico e idempotente (`scripts/skill-directives.ts`, `scripts/skill-apply.ts`, `scripts/skill-policy.ts`).
- **Seam único de decisão privilegiada** `guard()` → allow/hold/deny, sem fail-open, com replay de ação aprovada carregando a aprovação como concessão (`src/guard/guard.ts`, `src/guard/conformance.test.ts`).
- **Gateway de credenciais obrigatório e trocável por seam**, com egress lockdown opcional em rede Docker `--internal` e fail-fast (`src/gateway-providers/index.ts`, `src/egress-lockdown.ts`, `src/gateway-approval-coordinator.ts`).
- **Automodificação do agente sob aprovação de admin**: instalar pacotes ou servidor MCP reconstrói a imagem e reinicia o container após aprovação (`src/modules/self-mod/index.ts`, `container/agent-runner/src/mcp-tools/self-mod.ts`).
- **Proteção contra troca por symlink vinda do container** via `AnchoredDir` com `O_NOFOLLOW` segmento a segmento (`src/anchored-dir.ts`).
- **Memória em Markdown criada pelo próprio runner** e reinjetada em startup/clear/compact com orçamento por arquivo, sem leitura pelo host (`container/agent-runner/src/memory/scaffold.ts`, `session-hook.ts`, `context.ts`).
- **Setup assistido por Claude Code** em modo somente leitura para diagnosticar falhas, e handoff interativo com sessão retomável (`setup/lib/claude-assist.ts`, `setup/lib/claude-handoff.ts`).
