> Rascunho: z-ai/glm-5.3. Revisão provisória: XiaomiMiMo/MiMo-V2.6-Pro. Revisão Opus e auditoria Fable: pendentes.

# josephschmitt/monocle — relatório espectro

## Veredito (uma frase)
Motor de revisão humana real e bem testado em Go, que impõe um portão de bloqueio no laço do agente (hooks de fim de turno e saída de plano) com degradação silenciosa — mecanismo que o plano do zylos cobre apenas em fragmentos.

## O que o repositório faz de verdade (lido no código)
- Comando `hooks` com quatro subcomandos invocados pelo harness do agente: `exit-plan`, `enter-plan`, `mark-activity` e `on-stop`; todos os caminhos de erro saem com código 0 e stdout vazio para degradar ao comportamento padrão do agente — `cmd/monocle/hooks.go`, `HooksCmd`.
- Teto de espera de 10 s (`blockingHookMaxWait`) nos hooks bloqueantes quando ninguém pediu pausa; quando o revisor pediu pausa explicitamente, o motor ignora o teto e espera até a submissão — `cmd/monocle/hooks.go`, `blockingHookMaxWait`.
- O hook `exit-plan` decodifica o payload do Claude Code, envia o plano via `SubmitContentMsg` com ID derivado do basename do `planFilePath` (versionamento upsert), e depois abre uma segunda conexão para o poll bloqueante de feedback — `cmd/monocle/hooks.go`, `ExitPlanHookCmd.runClaude`.
- O hook `on-stop` bloqueia o fim do turno até aprovação, mas só quando o turno teve mudanças de arquivo (o `mark-activity` marca a sessão como "com mudanças não revisadas" nos eventos `PostToolUse` de `Edit|Write|NotebookEdit|MultiEdit`) — `cmd/monocle/hooks.go`, `OnStopHookCmd` / `MarkActivityHookCmd`; tabela de hooks em `internal/adapters/claude.go`, `claudeHooks`.
- Decisão emitida no formato de `PermissionRequest` do Claude Code: `allow` ou `deny` com a mensagem do revisor — `cmd/monocle/hooks.go`, `emitClaudePermissionDecision`.
- O hook `enter-plan` injeta contexto antes do planejamento, avisando que a saída de plano passará por revisor e reaproveitando feedback pendente; se o motor não está alcançável, fica fora do caminho do agente — `cmd/monocle/hooks.go`, `EnterPlanHookCmd.runClaude`.
- Timeout de segurança de 3600 s nas entradas de hook do `settings.json`, com comentário explicitando que o motor limita o próprio wait para que um binário do motor velho que ignore o `MaxWaitMs` nunca prenda o agente por dias — `internal/adapters/claude.go`, `blockingHookTimeoutSecs`.
- Interface `AgentAdapter` com `Register`/`Unregister`/`HasConfig`/`ConfigPaths`/`SetMode` para cinco agentes (claude, opencode, codex, gemini, pi), em dois modos (`ModeMCPTools` e `ModeSkills`); cada adaptador também expõe um `Detect()` fora da interface — `internal/adapters/agent.go`, `AgentAdapter`.
- Instalação e remoção cirúrgica de hooks no `settings.json` do Claude Code, identificando entradas próprias pelo sufixo do subcomando para não apagar hooks de terceiros — `internal/adapters/claude.go`, `claudeHookEntry`.
- Resolução do caminho do binário de hook: relativo ao projeto quando possível, absoluto no escopo global, por causa de subprocessos de hook que não herdam o PATH estendido por hooks de sessão — `internal/adapters/agent.go`, `ResolveHookCommand`.
- Daemon headless por repositório (`serve`) com socket Unix, arquivo de PID, dedução de timeout ocioso (flag > config > default), truncamento periódico do log de 5 MiB e desligamento por SIGINT/SIGTERM ou timeout ocioso — `cmd/monocle/serve.go`, `ServeCmd`.
- `stop` só sinaliza depois de provar que o PID é de um binário monocle (basename via `/proc/<pid>/exe` no Linux, `tasklist` CSV no Windows); em caso de dúvida, não remove o arquivo de PID nem sinaliza — `cmd/monocle/serve.go`, `StopCmd`; `cmd/monocle/pidproc_unix.go`, `pidProcessBasename`.
- Autospawn: se o socket não está vivo, remove socket velho, faz spawn do próprio binário desanexado (`setsid` no Unix, novo grupo de processo no Windows), abre log de stderr com `O_EXCL|O_NOFOLLOW` para fechar a janela TOCTOU em `/tmp`, sonda prontidão por até 10 s e, ao falhar, reporta o erro do log só se o próprio run o escreveu — `internal/adapters/autospawn.go`, `EnsureServe`.
- Gravação atômica de configs (temp + rename), leitura tolerante de JSON ausente e escrita de comandos em Markdown (Claude/OpenCode) e TOML (Gemini) a partir de um `commands.json` embutido — `internal/adapters/configutil.go`, `WriteFileAtomic`; `internal/adapters/commands.go`, `InstallMarkdownCommands`.
- Adaptador Pi com marcador de propriedade em prompts (`monocle-managed-prompt`) e checagem que recusa sobrescrever prompt do usuário sem marcador; remoção só apaga o que tem o marcador — `internal/adapters/pi.go`, `InstallPiPrompts` / `RemovePiPrompts`.

## Mecanismos que valem para o zylos
1. **Portão de revisão de fim de turno** (`cmd/monocle/hooks.go`, `OnStopHookCmd`; `internal/adapters/claude.go`, `claudeHooks`): hook `Stop` que bloqueia o agente até o humano aprovar, condicionado a ter havido escrita de arquivo. Converte "revisão de PR depois" em "revisão antes de continuar" — o laço de governança do F14/F37.3.
2. **Saída de plano como pedido de permissão** (`cmd/monocle/hooks.go`, `ExitPlanHookCmd`): o plano vira conteúdo revisável (`SubmitContentMsg`) e a resposta do revisor vira `allow`/`deny` no protocolo nativo do agente. Reusa o mecanismo de permissão existente em vez de inventar canal paralelo; alimenta 37.8/32.3.
3. **Teto de bloqueio com degradação silenciosa** (`cmd/monocle/hooks.go`, `blockingHookMaxWait`): 10 s quando não há revisor, espera indefinida só sob pausa explícita, e todo erro de hook degrada sem quebrar o agente. Evita o pior modo de falha do laço: agente "pendurado" para sempre.
4. **Timeout de backstop no settings.json** (`internal/adapters/claude.go`, `blockingHookTimeoutSecs`): 1 h no harness + teto no motor, com justificativa escrita de que versões antigas do motor não podem prender o agente. Defesa em profundidade contra incompatibilidade de versão.
5. **Registro/desregistro idempotente de hooks e MCP em cinco agentes** (`internal/adapters/agent.go`, `AgentAdapter`; `internal/adapters/claude.go`, `ClaudeAdapter.Register`): identificadores de propriedade, limpeza de configs legadas, modo `mcp-tools` vs `skills` por agente/escopo. Referência direta para o 27.14.
6. **Autospawn do daemon por repositório** (`internal/adapters/autospawn.go`, `EnsureServe`): cliente inicia o engine se necessário, desanexado, com log de erro de inicialização capturado. Importa para o F20 (daemon real) e a experiência "zero-setup".
7. **Parada segura por PID com prova de identidade** (`cmd/monocle/serve.go`, `StopCmd`; `cmd/monocle/pidproc_unix.go`, `pidProcessBasename`): nunca sinaliza PID que não é do próprio binário. O zylos terá daemon e CLI de controle (20.x); esse detalhe evita matar processo alheio.
8. **Arquivo de PID pareado ao socket + checagem de socket vivo por dial** (`cmd/monocle/serve.go`, `pidFilePath`; `internal/adapters/autospawn.go`, `socketAlive`): padrão simples de detectar daemon vivo e limpar socket velho.

## O que já existe no plano do zylos
- Portão no laço do agente e hooks de ciclo de vida: 37.3, 37.4, F14 (14.1, 14.3, 14.5), 35.3.
- Plano revisado por humano com bloqueio: 37.8, 32.3, 32.2, F15 (15.3, 15.4, 15.8).
- Servidor MCP completo e ferramentas que pedem aprovação: 27.1, 27.2, 27.3, 27.6.
- Push de eventos para execução em andamento: 37.19, 27.19 (a ponte AG-UI), 35.10.
- Daemon como serviço, supervisor, encerramento limpo: 20.1 a 20.7, 18.7.
- Registro/diagnóstico de agentes de código externos: 27.8 a 27.14, 27.27.
- Eventos de fora e aprovação pelo chat: 37.19.

## O que construir no zylos (como e por quê)
O que falta não é o portão em si — é o acabamento de operação que o monocle provou no código:

1. **Módulo de hook com teto duplo e degradação garantida** (`crates/zylos-agente/src/ganchos.rs`, perto do 37.3): implementar o padrão "teto no motor + teto de backstop no arquivo de config", com política: sem revisor conectado = espera ≤10 s e segue; pausa pedida = espera indefinida; qualquer erro no hook = sair sem efeito. Passos: definir os níveis de teto na API do `zylos-approval`, gerar as entradas de hook com marcador de propriedade e teste de não-clobber. Risco: o item 37.3 fala em hooks mas não em teto de bloqueio nem em degradação; sem isso o portão pode prender execuções.
2. **Política de parada por identidade de processo** (`crates/zylos-daemon/src/parada.rs`, dentro do F20): antes de sinalizar o PID do arquivo, provar que o binário é o zylos (no Windows via imagem do processo; no Linux via `/proc/<pid>/exe`), e nunca remover o PID file em caso de dúvida. Passos: helper por plataforma, teste com PID reutilizado. Risco: APIs de identidade de processo variam por SO; cobrir só Windows e Linux no primeiro corte.
3. **Autospawn do daemon com captura de erro de inicialização** (`crates/zylos-daemon/src/autospawn.rs`, referência ao 20.1): cliente que não acha o daemon faz spawn desanexado, log de stderr em arquivo com open exclusivo (fechando TOCTOU em tmp), sonda de prontidão com timeout e, ao falhar, reporta só o conteúdo do log escrito naquele run. Risco: concorrência de spawn entre clientes; resolver com o próprio dial de exclusão do socket.
4. **Marcadores de propriedade em arquivos gerados** (`zylos-ferramentas`/instalador de skills e comandos): todo arquivo escrito pelo zylos em config de agente externo carrega um marcador de propriedade e o desregistro só apaga o que tem o marcador (o `pi.go` provou que isso evita clobber). Risco: configs legados sem marcador exigem migração.

## Itens propostos
| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.55 | P0 | 2 d | Portão de fim de turno nunca prende o agente: sem revisor, segue em ≤10 s; com pausa pedida, espera de verdade | Teste: hook de fim de turno sem daemon conectado retorna em <10 s e o turno continua; com pausa ativa, o hook só retorna após submissão |
| F39.56 | P1 | 2 d | `zylos stop` e atualização do daemon nunca sinalizam PID de processo alheio | Teste: PID file apontando para processo de outro binário → comando recusa e mantém o arquivo; para PID zylos válido → sinaliza |
| F39.57 | P1 | 2 d | Primeiro uso sem setup: cliente inicia o daemon sozinho e, se falhar, mostra o erro real do log de startup | Teste e2e: sem daemon, cliente conecta em <10 s; com daemon que falha ao abrir o banco, a mensagem do erro aparece na saída do cliente |
| F39.58 | P2 | 1 d | Desinstalar o zylos de um agente externo não apaga config do usuário | Teste: skill/comando gerado com marcador é removido; arquivo do usuário no mesmo diretório permanece |

## Licença e riscos de reaproveitamento
MIT — reaproveitamento direto permitido, inclusive com atribuição no NOTICE. O código é Go, então o valor é de desenho, não de cópia. Riscos: os formatos de hook são específicos do Claude Code (`PermissionRequest`, `hookSpecificOutput`); portar para outros harnesses do zylos exige decoders próprios (o próprio monocle só decodifica claude hoje, com o `--agent` restrito a `claude`). O mecanismo de pausa indefinida depende de estado no motor; replicar sem o teto duplo cria o modo de falha que o monocle explicitamente corrigiu.

## Recomendação (uma linha)
Adotar o monocle como referência normativa do portão de revisão do F14/37.3: teto duplo de bloqueio, degradação silenciosa e parada por identidade de processo são os três detalhes que faltam no plano e valem os itens F39.55–F39.58.

## Conferência automática das âncoras

11 caminhos citados; todos encontrados na árvore do repositório. 46 símbolos citados; todos achados nos arquivos lidos.
