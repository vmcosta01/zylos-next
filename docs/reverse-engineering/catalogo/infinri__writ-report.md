> Rascunho: z-ai/glm-5.3. Revisão provisória: XiaomiMiMo/MiMo-V2.6-Pro. Revisão Opus e auditoria Fable: pendentes.

# infinri/writ — relatório espectro

## Veredito (uma frase)
O código confirmado mostra um canal de aprovação humana local maduro (WebAuthn passkeys obrigatórias, loopback, sessões de leitura sem poder de mutação, encerramento gracioso com códigos de saída e clock antirrollback), mas os crates `containment` e partes internas do `broker` citados na triagem não aparecem no material exibido e não podem ser confirmados.

## O que o repositório faz de verdade (lido no código)

1. Servidor de aprovação local com WebAuthn obrigatório: o entry point só constrói `PasskeyVerifier` (webauthn-rs), sem verificador de teste, sem fallback. `approval-server/src/main.rs` — `run`.
2. Configuração estrita e fail-closed: todo parâmetro é obrigatório e dado exatamente uma vez; falta, repetição, valor vazio ou inválido sai com código 2 antes de abrir o ledger ou bindar socket. Sem variável de ambiente e sem arquivo de configuração. `approval-server/src/lib.rs` — `ServerConfig::from_args`.
3. Porta 0 recusada: a origem `http://localhost:<porta>` precisa ser conhecida antes do bind; RP id fixado em `localhost`. `approval-server/src/lib.rs` — `ServerConfig::from_args`.
4. Clock confiável com recusa de rollback: `HostClock::start(SystemWall, Boottime, ledger)` usa marca d'água persistida; rollback não reconhecido (`clock.is_blocked()`) bloqueia a inicialização. `approval-server/src/main.rs` — `run`.
5. Listener só em loopback: Hyper HTTP/1 em `127.0.0.1`, checagem exata de `Host` e `Origin`, recusa de alvo em forma absoluta, Fetch Metadata (`Sec-Fetch-Site: same-origin` exigido), CSP sem script inline, `nosniff`, `frame-ancestors 'none'`, `no-referrer`, `no-store`. `approval/src/listener.rs` — `ApprovalListener`.
6. Sessões de leitura de no máximo 15 minutos (`MAX_SESSION_SECONDS = 900`), com rotação de token de sessão e CSRF no login; sessão de leitura nunca autoriza mudança de estado — mutações exigem cerimônia nova com user verification, operação, alvo e chave de idempotência escolhidos pelo servidor. `approval/src/listener.rs` — `MAX_SESSION_SECONDS` / doc do módulo.
7. Falha genérica e sem vazamento: recusa de login/ceremônia responde um único `refused` (404 idêntico para alvo fora de escopo, id adivinhado etc.); latência mínima fixa em login (`login_floor`) para não revelar decoys por tempo. `approval/src/listener.rs` — doc de respostas / `Limits::login_floor`.
8. Limites de transporte e de recursos: máximo de conexões, um pedido por conexão, limites de cabeçalho/corpo, timeouts, teto de cerimônias pendentes por sessão e global (incluindo desafios de login com vida de 120 s), com evição fail-closed. `approval/src/listener.rs` — `Limits`.
9. Encerramento gracioso limitado: primeiro sinal para de aceitar trabalho (novos pedidos recebem `503 stopping`), drena por `--drain-seconds` (1..30, padrão 10), segundo sinal sai com status 4, prazo rígido (drenagem + 5 s) com status 5; nada comprometido é reescrito. `approval-server/src/main.rs` — `run` / `control.stop_accepting_work`; `approval-server/src/shutdown.rs` — `arm` (referenciado e chamado em `main.rs`).
10. Sinais registrados antes de abrir o ledger. `approval-server/src/main.rs` — `main`.
11. Verificação de consistência do listener depois do bind: origem e RP id precisam bater com a configuração, senão o processo não serve. `approval-server/src/main.rs` — `run`.
12. Segurança de benchmarks destrutivos: scripts que apagam o grafo recusam execução sem `--run` no topo do arquivo (antes de imports pesados), exigem instância marcada descartável, recusam wipe com nós graph-first e fazem snapshot/restauração exata em `finally`. `benchmarks/scale_benchmark.py` — guard do `main`; `benchmarks/_corpus_safety.py` — `assert_safe_to_wipe`, `snapshot_graph`, `restore_full_corpus`; `benchmarks/run_benchmarks.py` — skip de módulo.
13. Identidade de sessão nunca adivinhada: scripts de gate/auditoria exigem `--session` ou variável de ambiente; o fallback `/tmp` foi removido com justificativa explícita no código. `bin/check-gates.sh` — bloco de validação de `SID`; `bin/audit-region.sh` — bloco "NO POINTER FALLBACK".
14. Sanitização de interpolação em shell: valores do operador chegam ao Python por ambiente (`WRIT_GATE_DIR`, `WRIT_SESSION`), não por string interpolada. `bin/check-gates.sh`.
15. Orçamentos de desempenho como portões com slack justificado: metas pass/fail, re-medição exigida antes de apertar e escala explícita para runners lentos (`WRIT_BENCH_BUDGET_SCALE`) com o motivo documentado. `benchmarks/bench_targets.py` — `COLD_START_BUDGET_S`, `INTEGRITY_BUDGET_MS`, `_BUDGET_SCALE`.

Observação: os fatos citados na triagem sobre `containment/src/lib.rs` (cgroups, bubblewrap, fdplan) e `broker/src/lib.rs` (`GrantService`, `LocalProcessSandbox`) não aparecem no código fornecido; o `writ_broker` aparece só como dependência importada (`clock`, `human`, `approval`). Não confirmado aqui.

## Mecanismos que valem para o zylos

**1. Aprovação humana por passkey WebAuthn em loopback.**
- Onde: `approval/src/listener.rs` (`ApprovalListener`), `approval/src/verifier.rs` (`PasskeyVerifier`), `approval/src/backend.rs` (`LedgerBackend`).
- Por quê: o zylos aprova ações perigosas pelo cockpit hoje (F15, 15.8). Um canal local que exige passkey com user verification, cerimônias de uso único ligadas à operação, sessão de leitura separada da mutação e respostas genéricas é mais forte que token de chat: phishing de decisão fica muito mais difícil.

**2. Sessão de leitura ≠ autorização de mutação.**
- Onde: `approval/src/listener.rs` — doc "Mutations" e `MAX_SESSION_SECONDS`.
- Por quê: separa "ver o pedido" de "aprovar o pedido". No zylos, isso impede que uma sessão de navegador aberta aprove qualquer coisa — cada mutação exige assinatura nova vinculada ao alvo, com checagem de fingerprint de exibição obsoleta.

**3. Clock confiável com marca d'água persistida e recusa de rollback.**
- Onde: `approval-server/src/main.rs` — `HostClock::start(SystemWall, Boottime, ...)`, `clock.is_blocked()`.
- Por quê: idempotência, recibos e expiração de aprovações (32.4, 35.1, 15.6) dependem de relógio confiável. Recusar subir com rollback não reconhecido evita reuso de aprovações expiradas e recibos com tempo falso.

**4. Encerramento gracioso com contrato de códigos de saída.**
- Onde: `approval-server/src/main.rs` — `run`; `approval-server/src/shutdown.rs` — `arm`.
- Por quê: o zylos tem daemon e supervisor (F20, 20.1). O padrão "503 para trabalho novo → drena → status 4/5 em sinal duplo/prazo" é diretamente reutilizável no gateway: o supervisor sabe distinguir parada limpa, interrupção e prazo estourado.

**5. Configuração fail-closed por linha de comando.**
- Onde: `approval-server/src/lib.rs` — `ServerConfig::from_args`, `ConfigError`.
- Por quê: padrão pequeno e copiável para binários do zylos: validar tudo antes de abrir banco ou bindar porta, sem default silencioso.

**6. Identidade de sessão nunca inferida + parâmetros por ambiente em shell.**
- Onde: `bin/check-gates.sh`, `bin/audit-region.sh`.
- Por quê: o zylos tem coordenador com vários agentes no mesmo repositório (31.x, 34.3). "Estado por sessão, sem fallback para a última vista" é exatamente o tipo de erro que gates e locks do zylos ainda podem cometer.

**7. Guardas de operação destrutiva com recusa, snapshot e restauração exata.**
- Onde: `benchmarks/_corpus_safety.py`, topo de `benchmarks/scale_benchmark.py` e `run_benchmarks.py`.
- Por quê: modelo para migrações e ferramentas de manutenção do zylos: recusa antes de qualquer efeito, snapshot byte-exato, restauração em `finally`, mensagem única de como rodar com segurança.

## O que já existe no plano do zylos

- Aprovação única e rota única: F15 (15.1–15.9), incluindo 15.8 (aprovação fora do cockpit, hoje Telegram/channels) e 15.6 (expiração). O requisito existe; o canal passkey não.
- Encerramento limpo: 18.7 (SIGTERM, Ctrl+C, `CTRL_BREAK_EVENT`) já cobre parte do mecanismo 4; os códigos de saída 4/5 e o 503 de "parando" são refinamento, não duplicação total.
- Idempotência e recibos: 32.4 e 35.1 — o clock antirrollback serve a esses itens, mas a marca d'água persistida não está no índice.
- Headers de segurança: 18.6 já cobre CSP restritiva para o cockpit servido.
- Sandbox nativo: 17.10–17.12 e 32.5 — a alegação da triagem sobre cgroups+bwrap não pode ser avaliada (código não exibido); se o crate `containment` existir, complementa o 17.11/32.5 no Linux.
- Assinatura e anti-replay: 35.4 (Ed25519) — diferente de WebAuthn, sem duplicação.
- Subagentes e coordenação: 37.13 e 34.3 tangenciam o mecanismo 6, mas não registram a regra "sem fallback de identidade".

## O que construir no zylos (como e por quê)

**A. Canal de aprovação local por passkey (crate `zylos-approval-passkey`).**
- Como: binário irmão do gateway (como o writ faz com `writ-approval-server`): listener loopback Hyper, `webauthn-rs` com RP id `localhost`, cerimônias begin/finish ligadas à operação e ao alvo, sessão de leitura de 15 min sem poder de mutação, respostas genéricas de recusa, limites de conexões/ceremônias. Integrar ao `zylos-approval` como verificador adicional ao lado do cockpit e do Telegram (15.8). Separar o SQLite do listener, como o writ faz (`approval` não linka o ledger).
- Por quê: aprovações de alta consequência (`sem_volta`, 31.5; compras, 32.15) ganham um canal resistente a phishing sem depender do navegador do cockpit.
- Riscos: passkey em loopback exige o humano na mesma máquina (acesso remoto é trabalho à parte com 32.12/iroh); webauthn-rs traz dependências novas (passar no `cargo deny`, 13.9/19.3).

**B. Clock confiável antirrollback no daemon (módulo `zylos-tempo-confiavel`).**
- Como: tabela no SQLite do gateway com marca d'água alta de `CLOCK_BOOTTIME` + wall; na subida, se o boottime atual < marca persistida sem ack do operador, recusar. Ack explícito de primeira classe via CLI/cockpit. Alimentar 32.4 e 35.1.
- Por quê: rollback de relógio quebra expiração de aprovação (15.6), recibos (35.1) e agenda (32.7); o plano não tem defesa hoje.
- Riscos: VMs pausadas e troca de CMOS geram falsos positivos — o ack precisa ser fácil; Windows não tem `CLOCK_BOOTTIME` (usar `GetTickCount64`).

**C. Contrato de encerramento com códigos de saída no gateway/daemon.**
- Como: emenda ao 18.7: 503 imediato para rotas de trabalho, drenagem configurável com teto rígido, segundo sinal → status 4, prazo → status 5; o supervisor do 20.1 lê esses códigos e decide reinício.
- Por quê: o 18.7 só pede "encerramento limpo"; sem contrato de saída, o supervisor não distingue parada intencional de queda.
- Riscos: baixo; cuidado com conexões SSE/AGUI de longa duração durante a drenagem.

**D. Regra "sem fallback de identidade" nos gates do coordenador.**
- Como: acrescentar a 34.3/37.13 uma regra explícita: estado por sessão/agente nunca inferido de "última atividade vista"; valores do operador passam por ambiente, não por interpolação em shell.
- Por quê: é a correção de bug documentada no writ (`bin/audit-region.sh`) e o erro correspondente ainda é possível no zylos.
- Riscos: mínimo; é convenção + teste.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.50 | P1 | 5–7 d | Aprovações de alta consequência assinadas por passkey na própria máquina, sem depender do navegador do cockpit | E2E: aprovar e recusar pedido via cerimônia WebAuthn em `127.0.0.1`; sessão de leitura de 15 min não consegue mutar; recusas devolvem resposta genérica idêntica |
| F39.51 | P1 | 3–4 d | Recibos, expirações e agenda sobrevivem a rollback de relógio: o sistema recusa/acknowledga em vez de confiar cegamente | Teste: persistir marca d'água, rebobinar `BOOTTIME` simulado, subida bloqueada sem ack; com ack explícito, sobe e registra no livro |
| F39.52 | P2 | 2–3 d | Parar o gateway/daemon distingue parada limpa de interrupção e de prazo estourado; o supervisor reinicia só quando deve | Teste: SIGTERM → 503 nas rotas de trabalho, drenagem conclui → status 0; segundo sinal → status 4; prazo estourado → status 5 |
| F39.53 | P2 | 1–2 d | Ferramentas de manutenção do zylos nunca apagam dados sem recusa prévia, snapshot exato e restauração garantida | Teste: comando destrutivo sem flag de confirmação recusa antes de efeitos; snapshot restaura o estado byte-equivalente em `finally` |

## Licença e riscos de reaproveitamento

- Licença MIT detectada: uso e adaptação livres, com atribuição no `THIRD-PARTY-NOTICES.md`.
- Dependência chave: `webauthn-rs` — verificar licença e versionamento no `deny.toml` do zylos (13.9/19.3). O writ isola o SQLite num crate separado do listener; copiar essa separação facilita testes sem banco.
- Risco de transplante: o writ assume ledger próprio com canal de aprovação configurado por dentro; no zylos o equivalente é o `zylos-approval` + gateway, e a cerimônia precisa casar com o esquema de 15.1.
- Risco de triagem: os crates `containment` e o interior do `broker` citados não puderam ser verificados; não incorporar ao plano sem leitura direta.

## Recomendação (uma linha)
Aprove F39.50 e F39.51 primeiro (passkey local e clock antirrollback), com F39.52 como emenda pequena ao 18.7 e F39.53 como padrão de engenharia para as ferramentas de manutenção.

## Conferência automática das âncoras

16 caminhos citados; todos encontrados na árvore do repositório. 39 símbolos citados; não achados nos arquivos lidos: `containment`, `GrantService`, `LocalProcessSandbox`, `CTRL_BREAK_EVENT`.
