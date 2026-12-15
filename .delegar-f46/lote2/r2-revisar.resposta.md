<!-- modelo: deepseek-ai/DeepSeek-V4.1-Flash-1017[1m] -->
**Achados:**

1. **mod.rs (~linha da mensagem de prazo) — gravidade: alta.** A concessão vencida nunca é rearmável: `inicio` só é definido na criação da `Sessao` e a mensagem diz "peça à pessoa para liberar de novo", mas nada na API/zera `inicio` quando a pessoa revalida. Ou seja, após os 30 min a execução fica bloqueada para sempre, contradizendo o aceite "concessão expira e pede revalidação". Correção: expor um caminho (comando Tauri/flag de revalidação) que reinicie `x.inicio = Instant::now()`, e documentar que "nova execução" é o mecanismo real — ajustar a mensagem para não prometer revalidação dentro da mesma execução.

2. **mod.rs (`sem_pessoa_no_teclado` chamado só em `clicar`/`digitar`/`tecla`) — gravidade: média.** Qualquer outra ação que mexa em mouse/teclado (se existir "mover", "arrastar", rolagem etc. no `agir`) não passa pelo guard, permitindo injetar enquanto a pessoa segura um modificador. Correção: aplicar o guard em toda ação que toque mouse/teclado, ou no início de `agir` para as ações de entrada.

3. **mod.rs (`atender` → `spawn_blocking(agir)`) — gravidade: média.** TOCTOU: o guard é checado em `atender`, mas a injeção roda depois, numa thread de bloqueio; a pessoa pode apertar Shift/Ctrl entre o check e o clique/tecla, somando entrada. Correção: mover `sem_pessoa_no_teclado()` para dentro de `agir`, imediatamente antes de cada injeção (e idealmente re-checar após uma pequena espera).

4. **maquina.rs (macOS/Linux `sistema::modificador_apertado` → `false`) — gravidade: média.** O aceite "tecla não é injetada se a pessoa segura um modificador" só vale no Windows; no macOS/Linux o agente injeta normalmente com modificadores pressionados, e o padrão do trait (`false`) também engana. Correção: no macOS usar `CGEventSourceFlagsState(kCGEventSourceStateCombinedSessionState)`; no Linux/X11 `XQueryKeymap`; e alterar a mensagem de recusa/erro para indicar que a checagem não é suportada na plataforma quando não for possível.

5. **mod.rs (`tocar_sessao`, prazo) — gravidade: baixa.** `prazo_min` conta desde a *primeira ação*, não desde a liberação; se a sessão já existir de um `listar_janelas` anterior ao consentimento explícito, o prazo começa antes da concessão real. Correção: renomear o campo/doc ("desde a primeira ação") ou resetar `inicio` no momento em que a pessoa concede.

6. **mod.rs (`sessoes` em memória) — gravidade: baixa.** Reiniciar o app zera `inicio` e `passos`, restaurando o controle sem revalidação. Correção: se o prazo é requisito de segurança, persistir o início da concessão (ou aceitar documentando).

7. **mod.rs (verificação do prazo após o guard de `parada`) — gravidade: baixa.** Se a pessoa parou via Esc dentro da janela do prazo, a mensagem de Esc tem precedência — correto; mas se o prazo venceu e depois a pessoa aperta Esc, a execução mostra "venceu" mesmo após Esc; apenas cosmeticamente enganoso. Correção: opcionalmente checar Esc primeiro se houver sinal de parada recente.

**Observação menor:** em `maquina.rs`, as constantes `VK_*` em windows-sys 0.59 são `u16` e `GetAsyncKeyState` espera `i32`/devolve `i16` — os casts `as i32`/`as u16` estão corretos, e o uso do bit alto (0x8000) ignorando o bit baixo depreciado está certo. O teste `liberacao_vence_no_prazo` manipula `inicio` diretamente, o que esconde que não há caminho real de revalidação (item 1).

**Não é achado:** falta `unsafe` indevido, feature do Cargo.toml correta, `Duration` sem overflow, `AtomicBool` com `SeqCst` adequado.

— deepseek-ai/DeepSeek-V4.1-Flash-1017 via GhostCLI · entrada 3249 / saída 1967 tokens
