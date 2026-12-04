> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# josephschmitt/monocle — relatório espectro

## Veredito (uma frase)
Motor de revisão humana real e bem testado em Go, que impõe um portão de bloqueio no laço do agente (hooks de fim de turno e saída de plano) com degradação silenciosa — mecanismo que o plano do zylos cobre apenas em fragmentos.

## O que o repositório faz de verdade (lido no código)
- Comando `hooks` com quatro subcomandos invocados pelo harness do agente: `exit-plan`, `enter-plan`, `mark-activity` e `on-stop`; todos os caminhos de erro saem com código 0 e stdout vazio para degradar ao comportamento padrão do agente — `cmd/monocle/hooks.go`, `HooksCmd`.
- Teto de espera de 10 s (`blockingHookMaxWait`) nos hooks bloqueantes quando ninguém pediu pausa; quando o revisor pediu pausa explicitamente, o motor ignora o teto e espera até a submissão — `cmd/monocle/hooks.go`, `blockingHookMaxWait`.
- O hook `exit-plan` decodifica o payload do Claude Code, envia o plano via `SubmitContentMsg` com ID derivado do basename do `planFilePath` (versionamento upsert), e depois abre uma segunda conexão para o poll bloqueante de feedback (o servidor de socket rejeita chamadas bloqueantes sobrepostas na mesma conexão) — `cmd/monocle/hooks.go`, `ExitPlanHookCmd.runClaude`.
- O hook `on-stop` bloqueia o fim do turno até aprovação, mas só quando o turno teve mudanças de arquivo; o `mark-activity` marca a sessão como "com mudanças não revisadas" quando uma ferramenta de escrita dispara — `cmd/monocle/hooks.go`, `OnStopHookCmd` / `MarkActivityHookCmd`; o estado vive em `hasUnreviewedActivity` no motor e é consumido pelo `handleAwaitReview` — `internal/core/engine_impl.go`, `hasUnreviewedActivity`.
- Decisão emitida no formato de `PermissionRequest` do Claude Code: `allow` ou `deny` com a mensagem do revisor — `cmd/monocle/hooks.go`, `emitClaudePermissionDecision`.
- O hook `enter-plan` injeta contexto antes do planejamento, avisando que a saída de plano passará por revisor e reaproveitando feedback pendente; se o motor não está alcançável, fica fora do caminho do agente — `cmd/monocle/hooks.go`, `EnterPlanHookCmd.runClaude`.
- Interface `AgentAdapter` com `Name`/`Label`/`SetMode`/`ConfigPaths`/`HasConfig`/`Register`/`Unregister` para cinco agentes (claude, opencode, codex, gemini, pi), em dois modos (`ModeMCPTools` e `ModeSkills`), com modo padrão por agente/escopo — `internal/adapters/agent.go`, `AgentAdapter`, `DefaultIntegrationModeForScope`.
- Resolução do caminho do binário de hook: relativo ao projeto quando possível, absoluto no escopo global, porque subprocessos de hook não herdam o PATH estendido por hooks de sessão — e um binário velho resolvido por PATH falha silenciosamente — `internal/adapters/agent.go`, `ResolveHookCommand`.
- Servidor MCP sobre stdio com dois modos: ferramentas de revisão (`review_status`, `get_feedback`, `send_artifact`, `add_files`) e o canal experimental `claude/channel`, que empurra eventos do motor (`feedback_submitted`, `pause_changed`) como notificações; no modo só-canal, as notificações apontam para comandos CLI em vez de ferramentas — `internal/mcp/server.go`, `Run`; `internal/mcp/engine.go`, `engineConn.run`.
- O servidor MCP resolve o socket do motor pelos roots do cliente MCP quando `MONOCLE_SOCKET` não está definido (caso de apps desktop) — `internal/mcp/server.go`, `resolveSocketFromRoots`.
- Cliente de socket resiliente: reconexão com redial preguiçoso, teardown por "pacote" de conexão para evitar que um readLoop velho feche conexão nova, subscribe em modo `Passive=true` para a TUI não virar agente anexado, e timeout de 10 s no ack de subscribe — `internal/client/engine_client.go`, `EngineClient.dialAndSubscribe`, `subscribeAckTimeout`.
- Daemon headless por repositório (`serve`) com socket Unix, arquivo de PID pareado ao socket (`<socket>.pid`), dedução de timeout ocioso (flag > config > default), truncamento periódico do log de 5 MiB e desligamento por SIGINT/SIGTERM ou timeout ocioso — `cmd/monocle/serve.go`, `ServeCmd`, `pidFilePath`, `capLogFile`.
- `stop` só sinaliza depois de provar que o PID é de um binário monocle (basename do executável com prefixo "monocle"); se o basename vem vazio e o PID está vivo, recusa sinalizar e mantém o arquivo de PID; o caminho do basename é separado por plataforma (`pidproc_unix.go` / `pidproc_windows.go`) — `cmd/monocle/serve.go`, `StopCmd`, `pidLooksLikeMonocle`, `pidProcessBasename`.
- Gravação do PID com limpeza garantida via `defer removePIDFile`, recusa de duplo `serve` por dial de prova no socket antes de alocar o motor — `cmd/monocle/serve.go`, `ServeCmd.Run`.
- O motor mantém config atrás de `atomic.Pointer` para leitores concorrentes e separa eventos por tipo com assinatura/cancelamento — `internal/core/engine_impl.go`, `Engine`; `internal/core/engine.go`, `EngineAPI`.

## Mecanismos que valem para o zylos
1. **Portão de revisão de fim de turno** (`cmd/monocle/hooks.go`, `OnStopHookCmd`; `internal/core/engine_impl.go`, `hasUnreviewedActivity`): hook de fim de turno que bloqueia o agente até o humano aprovar, condicionado a ter havido escrita de arquivo. Converte "revisão de PR depois" em "revisão antes de continuar" — o laço de governança do F14/F37.3.
2. **Saída de plano como pedido de permissão** (`cmd/monocle/hooks.go`, `ExitPlanHookCmd`): o plano vira conteúdo revisável (`SubmitContentMsg`) e a resposta do revisor vira `allow`/`deny` no protocolo nativo do agente. Reusa o mecanismo de permissão existente em vez de inventar canal paralelo; alimenta 37.8/32.3.
3. **Teto de bloqueio com degradação silenciosa** (`cmd/monocle/hooks.go`, `blockingHookMaxWait`): 10 s quando não há revisor, espera indefinida só sob pausa explícita, e todo erro de hook degrada sem quebrar o agente. O comentário do código registra o motivo: sem teto, o hook bloquearia pelo timeout do harness (historicamente 96 h) e o agente pareceria pendurado entre turnos.
4. **Registro/desregistro idempotente em cinco agentes, em dois modos** (`internal/adapters/agent.go`, `AgentAdapter`, `DefaultIntegrationModeForScope`): modo `mcp-tools` vs `skills` por agente/escopo, com fallback de modo para o Pi quando o MCP não está configurado. Referência direta para o 27.14.
5. **Resolução de caminho de binário para hooks** (`internal/adapters/agent.go`, `ResolveHookCommand`): hooks não herdam o PATH da sessão; gravar "monocle" cru no config faz o hook pegar binário velho e falhar em silêncio. Detalhe que evita a classe de bug "meu hook não dispara".
6. **Canal de push dentro do MCP com fallback para CLI** (`internal/mcp/server.go`, `Run`; `internal/mcp/engine.go`, `handleEvent`): eventos do motor chegam como notificação de canal e a instrução diz ao agente para usar ferramenta (modo tools) ou comando `--wait` (modo skills). Padrão para o 37.19 e para o modo skills do 37.12.
7. **Autospawn do daemon por repositório** (`internal/adapters/autospawn.go`, arquivo presente na árvore; cliente com redial em `internal/client/engine_client.go`): o motor sobe sozinho quando um cliente não o encontra, com teto de log e timeout ocioso — importa para o F20 e a experiência "zero-setup".
8. **Parada segura por PID com prova de identidade** (`cmd/monocle/serve.go`, `StopCmd`, `pidLooksLikeMonocle`; `cmd/monocle/pidproc_unix.go`, `pidProcessBasename`): nunca sinaliza PID que não é do próprio binário; em caso de dúvida, não remove o PID file nem sinaliza. O zylos terá daemon e CLI de controle (20.x); esse detalhe evita matar processo alheio.

## O que já existe no plano do zylos
- Portão no laço do agente e hooks de ciclo de vida: 37.3, 37.4, F14 (14.1, 14.3, 14.5), 35.3.
- Plano revisado por humano com bloqueio: 37.8, 32.3, 32.2, F15 (15.3, 15.4, 15.8).
- Servidor MCP completo e ferramentas que pedem aprovação: 27.1, 27.2, 27.3, 27.6.
- Push de eventos para execução em andamento: 37.19, 27.19 (a ponte AG-UI), 35.10.
- Daemon como serviço, supervisor, encerramento limpo: 20.1 a 20.7, 18.7.
- Registro/diagnóstico de agentes de código externos: 27.8 a 27.14, 27.27.
- Skills completas com modo sob comando: 37.12.

## O que construir no zylos (como e por quê)
O que falta não é o portão em si — é o acabamento de operação que o monocle provou no código:

1. **Módulo de hook com teto duplo e degradação garantida** (`crates/zylos-agente/src/ganchos.rs`, perto do 37.3): implementar o padrão "teto no motor + teto de backstop no arquivo de config", com política: sem revisor conectado = espera ≤10 s e segue; pausa pedida = espera indefinida; qualquer erro no hook = sair sem efeito; caminho de binário resolvido como absoluto/relativo ao projeto porque hooks não herdam PATH. Passos: definir os níveis de teto na API do `zylos-approval`, gerar as entradas de hook com marcador de propriedade e teste de não-clobber. Risco: o item 37.3 fala em hooks mas não em teto de bloqueio nem em degradação; sem isso o portão pode prender execuções.
2. **Política de parada por identidade de processo** (`crates/zylos-daemon/src/parada.rs`, dentro do F20): antes de sinalizar o PID do arquivo, provar que o binário é o zylos (no Windows via imagem do processo; no Linux via `/proc/<pid>/exe`), e nunca remover o PID file em caso de dúvida. Passos: helper por plataforma, teste com PID reutilizado. Risco: APIs de identidade de processo variam por SO; cobrir só Windows e Linux no primeiro corte.
3. **Autospawn do daemon com captura de erro de inicialização** (`crates/zylos-daemon/src/autospawn.rs`, referência ao 20.1): cliente que não acha o daemon faz spawn desanexado, log de stderr em arquivo com teto de tamanho e open exclusivo, sonda de prontidão com timeout e, ao falhar, reporta só o conteúdo do log escrito naquele run. Risco: concorrência de spawn entre clientes; resolver com o próprio dial de exclusão do socket (o monocle prova isso em `ServeCmd.Run`).
4. **Marcadores de propriedade em arquivos gerados** (`zylos-ferramentas`/instalador de skills e comandos): todo arquivo escrito pelo zylos em config de agente externo carrega um marcador de propriedade e o desregistro só apaga o que tem o marcador. Risco: configs legados sem marcador exigem migração.

## Itens propostos
| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.55 | P0 | 2 d | Portão de fim de turno nunca prende o agente: sem revisor, segue em ≤10 s; com pausa pedida, espera de verdade | Teste: hook de fim de turno sem daemon conectado retorna em <10 s e o turno continua; com pausa ativa, o hook só retorna após submissão |
| F39.56 | P1 | 2 d | `zylos stop` e atualização do daemon nunca sinalizam PID de processo alheio | Teste: PID file apontando para processo de outro binário → comando recusa e mantém o arquivo; para PID zylos válido → sinaliza |
| F39.57 | P1 | 2 d | Primeiro uso sem setup: cliente inicia o daemon sozinho e, se falhar, mostra o erro real do log de startup | Teste e2e: sem daemon, cliente conecta em <10 s; com daemon que falha ao abrir o banco, a mensagem do erro aparece na saída do cliente |
| F39.58 | P2 | 1 d | Desinstalar o zylos de um agente externo não apaga config do usuário | Teste: skill/comando gerado com marcador é removido; arquivo do usuário no mesmo diretório permanece |

## Licença e riscos de reaproveitamento
MIT — reaproveitamento direto permitido. O código é Go, então o valor é de desenho, não de cópia. Riscos: os formatos de hook são específicos do Claude Code (`PermissionRequest`, `hookSpecificOutput`); portar para outros harnesses do zylos exige decoders próprios — o próprio monocle só decodifica claude hoje, com o `--agent` restrito a `claude`. O mecanismo de pausa indefinida depende de estado no motor (`hasUnreviewedActivity` + pausa); replicar sem o teto duplo cria o modo de falha que o monocle explicitamente corrigiu (comentário de `blockingHookMaxWait` cita o timeout histórico de 96 h).

## Recomendação (uma linha)
Adotar o monocle como referência normativa do portão de revisão do F14/37.3: teto duplo de bloqueio, degradação silenciosa e parada por identidade de processo são os detalhes que faltam no plano e valem os itens F39.55–F39.58.

## Auditoria independente

Veredito da auditoria: APROVADO COM RESSALVAS
- Âncoras verificadas no código existem e correspondem: `blockingHookMaxWait` (10 s, comentário do "96h"), `emitClaudePermissionDecision`, segunda conexão para poll, `ResolveHookCommand`, `pidLooksLikeMonocle`, `capLogFile` (5 MiB), `hasUnreviewedActivity`, `resolveSocketFromRoots`, `ChannelsOnly` — todas confirmadas nos arquivos citados.
- Itens do plano citados (37.3/37.4/37.8/37.12/37.19, F14 14.1/14.3/14.5, F15 15.3/15.4/15.8, 32.2/32.3, 27.1–27.14/27.19/27.27, 20.1–20.7, 18.7, 35.3/35.10) todos existem no índice; F39.55–F39.58 não duplicam nada e respeitam a regra "itens novos começam em F39".
- Ressalva 1: `OnStopHookCmd`/`MarkActivityHookCmd` aparecem apenas como declaração de struct no trecho exibido; a lógica de bloqueio condicional a mudanças de arquivo e o consumo por `handleAwaitReview` não são visíveis no código fornecido — afirmação plausível (o texto de ajuda confirma o condicional) mas não integralmente verificável.
- Ressalva 2: `internal/adapters/autospawn.go` consta na árvore, porém seu conteúdo não foi exibido; os detalhes do mecanismo 7 dependem de arquivo não mostrado.
- Ressalva 3: prioridade P0 do F39.55 é discutível — o risco de o portão prender o agente existe, mas o plano do zylos (37.3) é guarda de governança própria, não hook externo ao harness; P1 seria defensável.
- Ponto a favor do relatório: ele declara explicitamente a limitação do monocle ao agente "claude" (`enum:"claude"` no código confirma), em vez de generalizar.
- Nenhuma âncora fabricada foi encontrada; a degradação silenciosa ("exit 0, stdout vazio") bate com `HooksCmd` e `hookDebug`.

## Conferência automática das âncoras

12 caminhos citados; todos encontrados na árvore do repositório. 54 símbolos citados; todos achados nos arquivos lidos.
