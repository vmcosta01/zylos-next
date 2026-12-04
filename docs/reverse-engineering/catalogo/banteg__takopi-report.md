> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# banteg/takopi — relatório espectro

## Veredito (uma frase)
Takopi é um bot Telegram multi-engine maduro (Python, MIT) que orquestra CLIs de agentes externos (Codex, Claude, OpenCode, Pi) via subprocess JSONL com resume tokens, roteamento de runners e resolução hierárquica de engine/modelo por tópico/chat — a camada que o plano do zylos desenha só de forma parcial.

## O que o repositório faz de verdade (lido no código)

1. **Roteador de runners por engine**: `AutoRouter` mantém `RunnerEntry` por `EngineId` com status tipado (`ok`, `missing_cli`, `bad_config`, `load_error`); rejeita engine duplicado e default não configurado (`src/takopi/router.py`, `AutoRouter`). `RunnerEntry.available` trata `bad_config` como "rodável com defaults, mas avisar".
2. **Extração de resume token de qualquer texto**: `AutoRouter.extract_resume` tenta o padrão de resume de cada runner registrado e devolve o primeiro token; `resolve_resume` também olha o texto da mensagem respondida (`src/takopi/router.py`, `extract_resume`; `resolve_resume`). "Responder a uma mensagem antiga retoma a sessão certa" funciona sem estado no bot.
3. **Runner genérico de subprocess JSONL**: `JsonlSubprocessRunner` define hooks (`command`, `build_args`, `stdin_payload`, `env`, `translate`) e traz tratamento de linhas JSON inválidas, erros de tradução, rc≠0 e stream sem evento de resultado — sempre emitindo `CompletedEvent` com o resume token achado ou o esperado (`src/takopi/runner.py`, `JsonlSubprocessRunner.process_error_events`).
4. **Trava de sessão por token**: `SessionLockMixin` mantém `WeakValueDictionary` de semáforos chaveados por `f"{token.engine}:{token.value}"` (construído em `SessionLockMixin.lock_for`). Com resume prévio, a trava é adquirida em `run_with_resume_lock`; sem resume, é adquirida tardiamente no `StartedEvent` (que traz o token novo) em `BaseRunner.run_locked` (`src/takopi/runner.py`, `SessionLockMixin`; `BaseRunner.run_locked`). Evita duas execuções concorrentes na mesma sessão do CLI externo.
5. **Bridge transporte↔tarefa**: `RunningTask`/`RunningTasks` mapeia `MessageRef` → tarefa em andamento, com `resume_ready`, `cancel_requested`, `done` como `anyio.Event` (`src/takopi/runner_bridge.py`, `RunningTask`). Cancelamento e "qual sessão virou" são explícitos.
6. **Progresso editado no lugar**: `ProgressEdits` renderiza estado via `ProgressTracker`/`Presenter` e só edita a mensagem se o texto mudou; sinaliza por canal de memória de capacidade 1 (`src/takopi/runner_bridge.py`, `ProgressEdits.run`). Uma mensagem de progresso por turno, editada — não spam.
7. **Remoção da linha de resume do prompt**: `_strip_resume_lines` filtra linhas de resume do texto antes de montar o prompt, com fallback para `"continue"` (`src/takopi/runner_bridge.py`, `_strip_resume_lines`).
8. **Comando `/agent` com permissão de admin**: `_check_agent_permissions` verifica `get_chat_member` e só permite `creator`/`administrator` mudar o default de engine em grupo; chat privado passa livre (`src/takopi/telegram/commands/agent.py`, `_check_agent_permissions`).
9. **Resolução hierárquica com rótulo de origem**: `/agent` mostra `engine` com origem (`directive`, `topic_default`, `chat_default`, `project_default`, `global_default`) e `model`/`reasoning` com origem (`topic_override`, `chat_default`, `default`) (`src/takopi/telegram/commands/agent.py`, `_handle_agent_command`).
10. **Projetos com worktrees e mapa de chat**: `ProjectConfig` (alias, path, `worktrees_dir`, `default_engine`, `chat_id`) e `ProjectsConfig.project_for_chat` roteiam chat_id → projeto; validação rejeita alias igual a engine/comando reservado, chat duplicado e chat igual ao chat padrão do transporte (`src/takopi/config.py`, `ProjectConfig`; `src/takopi/settings.py`, `TakopiSettings.to_projects_config`).
11. **Config escrita atomicamente**: `write_config` grava em arquivo temporário com `fsync` e `os.replace` (`src/takopi/config.py`, `write_config`).
12. **Sistema de plugins com API versionada e allowlist**: `TAKOPI_PLUGIN_API_VERSION = 1`, entrypoints em três grupos (`takopi.engine_backends`, `takopi.transport_backends`, `takopi.command_backends`), detecção de id duplicado entre distribuições, ids reservados e allowlist por distribuição (`src/takopi/api.py`, `TAKOPI_PLUGIN_API_VERSION`; `src/takopi/plugins.py`, `_discover_entrypoints`).
13. **Onboarding testável com UI scriptada**: `ScriptedUI`/`ScriptedServices` reproduzem o fluxo de primeira execução (modos assistant/handoff/workspace, validação de tópicos, engines ausentes) sem Telegram real (`scripts/onboarding_preview.py`, `ScriptedUI`).
14. **Config validada por pydantic com migração**: `TakopiSettings` rejeita chaves legadas de Telegram com mensagem de correção e roda `migrate_config_file` no load (`src/takopi/settings.py`, `_reject_legacy_telegram_keys`).

## Mecanismos que valem para o zylos

**1. Resume token como contrato de sessão** (`src/takopi/runner.py`, `ResumeTokenMixin`; `src/takopi/router.py`, `extract_resume`; `src/takopi/runner_bridge.py`, `_strip_resume_lines`)
O que é: cada runner declara uma regex de resume; o token inclui o engine, o router resolve qual runner atende, e a linha de resume é removida do prompt antes de rodar. Por que importa: o zylos planeja delegar a Claude/Codex/ACP (27.8-27.13) mas não tem um mecanismo concreto de "retomar a sessão do agente externo a partir do texto do canal". Este é o padrão mais simples e testado que existe.

**2. Runner de subprocess com ciclo de falha completo** (`src/takopi/runner.py`, `JsonlSubprocessRunner`)
O que é: classe base com hooks por engine e tratamento uniforme de JSON inválido, rc≠0, stream vazio — sempre fechando com `CompletedEvent(ok=false)` e o resume token recuperável. Por que importa: os itens 27.9/27.10 do zylos vão parser `claude -p --output-format stream-json` e `codex exec --json`; sem essa base, cada engine reinventa o tratamento de erro.

**3. Trava de sessão por token com aquisição tardia** (`src/takopi/runner.py`, `SessionLockMixin`; `BaseRunner.run_locked`)
O que é: semáforo por sessão, com chave `f"{token.engine}:{token.value}"` construída em `SessionLockMixin.lock_for`; quando não há resume, a trava só é adquirida ao ver o `StartedEvent` (que traz o token novo). Por que importa: para o F31 (muitos agentes no mesmo repositório) e 34.3, serializar acessos à mesma sessão externa evita corrida de estado.

**4. Resolução hierárquica de engine/modelo/reasoning com origem visível** (`src/takopi/telegram/commands/agent.py`, `_handle_agent_command`)
O que é: cinco camadas (diretiva > tópico > chat > projeto > global), override por tópico e chat, permissão de mudança restrita a admins de grupo, e o comando mostra a origem de cada valor. Por que importa: é a política por canal que o F16/F28 citam de forma abstrata; o rótulo de origem resolve disputas de configuração sem debug.

**5. Router com diagnóstico de disponibilidade** (`src/takopi/router.py`, `RunnerEntry`/`EngineStatus`)
O que é: status de cada engine (`missing_cli`, `bad_config`, `load_error`) e regra de disponibilidade que degrada com aviso em vez de bloquear. Por que importa: alimenta diretamente o "detecção e diagnóstico" do 27.14 (`zylos-cli doutor`).

**6. Bridge de transporte com RunningTask por mensagem** (`src/takopi/runner_bridge.py`, `RunningTask`)
O que é: mapa `MessageRef → RunningTask` com eventos de cancelamento e conclusão; uma mensagem de progresso editada no lugar, renderizada só quando muda. Por que importa: para o canal do zylos (35.10 "mensagem nova cancela a geração", 37.19 "aprovação pelo chat"), este é o desenho de referência da camada entre canal e execução.

**7. Projetos roteados por chat com worktrees** (`src/takopi/config.py`, `ProjectConfig`)
O que é: alias → path + diretório de worktrees + chat_id; validação forte contra duplicidade e conflito com o chat do transporte. Por que importa: o 31.8 (worktree por conversa) e 37.13/37.15 (subagentes e divisão de mudança com worktree) ganham um modelo de configuração já validado.

**8. Plugins com allowlist e id único** (`src/takopi/plugins.py`, `_discover_entrypoints`)
O que é: descoberta por entrypoint com verificação de id válido, ids reservados, detecção de duplicata entre distribuições e allowlist por nome de distribuição. Por que importa: o zylos tem catálogo de skills/plugins (35.4 assinatura Ed25519); a checagem de duplicata/reservado é complemento barato e valioso.

## O que já existe no plano do zylos

- **Trait de agentes externos e runners Claude/Codex/ACP (itens 27.8-27.13)**: cobrem a delegação em si; o takopi informa o *formato* do resume token e os hooks do runner, não muda os itens.
- **Diagnóstico de engines**: 27.14 (`zylos-cli doutor`) cobre detecção de CLI ausente/config ruim — o `EngineStatus` do takopi detalha o que reportar.
- **Permissão e política por canal**: 35.8 (contexto em camadas), 32.8 (política declarativa), 16.2-16.3 (identidade por tenant) cobrem parte — mas nenhum item define a hierarquia tópico>chat>projeto>global com origem visível para seleção de engine/modelo.
- **Projetos e worktrees**: 31.8 (worktree), 37.13 (subagentes com worktree), 37.15 (worktrees em divisão de mudança), 31.1/31.2 (núcleo e API do projeto) — o mapa chat→projeto do takopi é o complemento de configuração e validação do 31.1/31.2.
- **Cancelamento pelo canal**: 35.10 (preempção nos canais) já cobre o `cancel_requested` do `RunningTask`.
- **Plugins assinados e integridade**: 32.9 e 35.4 cobrem; a checagem de duplicata de id do takopi pode ser citada no aceite do 32.9.

## O que construir no zylos (como e por quê)

**A. `ResumeToken` tipado como contrato entre canais e agentes externos** — não existe no plano.
Módulo: `crates/zylos-ferramentas/src/agentes_externos/token.rs` (perto do 27.8). Enum `TokenExterno { engine, valor, origem }` com parser por engine (regex/formato próprio de cada CLI), formatador de linha de resume e resolvedor que tenta todos os engines registrados, incluindo o texto da mensagem respondida. Passos: (1) definir o tipo e o trait com `extrair`/`formatar`/`eh_linha_resume`; (2) cada runner em 27.9/27.10 registra seu padrão; (3) o canal extrai o token antes de montar o prompt e remove a linha. Riscos: formatos de sessão dos CLIs mudam sem aviso — mitigar com fixtures gravadas e teste de contrato por engine.

**B. Trava de sessão externa com aquisição no primeiro evento** — não existe no plano (37.15 fala de worktrees, não de sessões externas).
Módulo: `crates/zylos-agente/src/trava_sessao.rs`. `DashMap<String, Arc<Semaphore>>` (tokio) chaveada por `engine:valor` (como a chave `f"{token.engine}:{token.value}"` do `SessionLockMixin.lock_for`); aquisição tardia ao receber o primeiro evento que revela o id de sessão. Risco: vazamento de entradas — usar estrutura que limpa ao soltar (equivalente do `WeakValueDictionary`), testável com duas execuções concorrentes na mesma sessão.

**C. Resolução hierárquica de engine/modelo com origem explícita** — não existe no plano com este desenho.
Módulo: `crates/zylos-gateway/src/selecao.rs`. Struct `Selecao { valor, origem: Origem }` com camadas fixas (prompt do usuário > conversa > chat/canal > projeto > global) e comando de exibição que imprime a origem. Regra de permissão: mudar default de camada coletiva exige papel de admin (integra com F16). Risco: generalizar demais; começar com três campos (engine, modelo, reasoning) como o takopi.

**D. Mapa canal→projeto com validação forte** — parcialmente no 31.1/31.2, mas sem as validações.
Módulo: `crates/zylos-empresa::projeto` (config). Validações do takopi a copiar: alias não pode colidir com nome de ferramenta/comando, chat não pode estar em dois projetos, chat do projeto não pode ser o chat padrão do gateway, gravação atômica da config (temp + fsync + rename). Risco: baixo; é trabalho de validação e teste.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.40 | P0 | 2-3 d | Responder a uma execução antiga do Claude/Codex retoma a sessão certa do agente externo, sem comando novo | Teste de contrato por engine com fixtures gravadas: token extraído do texto e da mensagem respondida; linha de resume não vira prompt |
| F39.41 | P1 | 1-2 d | Duas conversas não corrompem a mesma sessão externa; erro claro em vez de resultado misturado | Teste com duas tarefas concorrentes no mesmo token: uma espera; trava liberada ao concluir e sem vazamento de entrada |
| F39.42 | P1 | 2 d | Comando de configuração mostra de onde veio cada valor (conversa, canal, projeto, global); mudança de default coletiva exige papel de admin | Teste E2E: override em 3 camadas, exibição rotula a origem, tentativa de não-admin falha com mensagem |
| F39.43 | P2 | 1 d | Config de projeto/canal rejeita colisões na hora de salvar, com mensagem que diz o conflito | Testes: alias colidindo com comando, chat em dois projetos, chat igual ao do gateway; gravação atômica verificada por rename |

## Licença e riscos de reaproveitamento
MIT — reaproveitamento livre, inclusive verbatim. Riscos: o código é Python/anyio, então a transferência é de *desenho*, não de código; os formatos de resume dos CLIs (Claude/Codex/OpenCode/Pi) não são oficiais e mudam — manter fixtures gravadas e versão do parser por engine; a camada Telegram do takopi acopla permissão ao modelo de membros do Telegram, que no zylos deve ser substituído pelo modelo de tenant/papel do F16.

## Recomendação (uma linha)
Copiar o desenho do resume token + runner JSONL + trava de sessão como espinha dorsal dos itens 27.8-27.13, e a resolução hierárquica com origem visível como base da política por canal — quatro itens novos (F39.40-F39.43), sem duplicar o que o plano já cobre.

## Auditoria independente

Veredito da auditoria: APROVADO
- Âncoras verificadas no código: `AutoRouter`, `RunnerEntry.available` (trata `bad_config` como rodável), `extract_resume`/`resolve_resume` com texto da resposta (`router.py`), `JsonlSubprocessRunner` com `process_error_events`/`stream_end_events` emitindo `CompletedEvent` com `found_session or resume` (`runner.py`) — todas existem como descrito.
- `SessionLockMixin.lock_for` usa `WeakValueDictionary` com chave `f"{token.engine}:{token.value}"` e `BaseRunner.run_locked` faz aquisição tardia no `StartedEvent` — confere literalmente com o código.
- `RunningTask`/`RunningTasks` (mapa `MessageRef`→tarefa, `resume_ready`/`cancel_requested`/`done`), `ProgressEdits.run` com `create_memory_object_stream(1)` e edição só quando `rendered != last_rendered`, e `_strip_resume_lines` com fallback `"continue"` — todos presentes em `runner_bridge.py`.
- `_check_agent_permissions` (creator/administrator, privado liberado) e rótulos de origem (`directive`…`global_default`; `topic_override`/`chat_default`/`default`) conferem com `agent.py`.
- Validações de projeto (alias vs engine/reservado, chat duplicado, chat igual ao do transporte) em `TakopiSettings.to_projects_config`; `write_config` com tmp+fsync+`os.replace`; `TAKOPI_PLUGIN_API_VERSION = 1` e `_discover_entrypoints` com reservados/duplicatas/allowlist — confirmados.
- Referências ao plano conferem: 27.8-27.13, 27.14, 31.1/31.2/31.8, 32.8/32.9, 34.3, 35.4/35.8/35.10, 37.13/37.15/37.19 existem no índice; itens novos começam em F39, então F39.40-F39.43 não colidem nem duplicam itens listados.
- Ressalva menor (não invalida): "sem estado no bot" para resume via resposta é plausível mas depende do transporte fornecer `reply_to_text`; e o relatório omite que `SessionLockMixin` é por instância de runner (chave por engine já isola), detalhe que o item F39.41 deve preservar.

## Conferência automática das âncoras

9 caminhos citados; todos encontrados na árvore do repositório. 72 símbolos citados; todos achados nos arquivos lidos. Houve um passe de correção das âncoras.
