> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# infinri/writ — relatório espectro

## Veredito (uma frase)
O código confirmado mostra um canal de aprovação humana local maduro (WebAuthn passkeys obrigatórias, loopback, sessão de leitura sem poder de mutação, encerramento gracioso com códigos de saída e clock antirrollback) e, ao contrário do que a triagem dizia, os crates `broker` e `containment` também estão no material e confirmam GrantService, LocalProcessSandbox, launcher com cgroups + bubblewrap e fdplan.

## O que o repositório faz de verdade (lido no código)

1. Servidor de aprovação local com WebAuthn obrigatório: o entry point só constrói `PasskeyVerifier` (webauthn-rs), sem verificador de teste, sem fallback. `approval-server/src/main.rs` — `run`.
2. Configuração estrita e fail-closed: todo parâmetro é obrigatório e dado exatamente uma vez; falta, repetição, valor vazio ou inválido sai com código 2 antes de abrir o ledger ou bindar socket. Sem variável de ambiente e sem arquivo de configuração. `approval-server/src/lib.rs` — `ServerConfig::from_args`.
3. Porta 0 recusada: a origem `http://localhost:<porta>` precisa ser conhecida antes do bind; RP id fixado em `localhost` (`RP_ID`). `approval-server/src/lib.rs` — `ServerConfig::from_args`.
4. Clock confiável com recusa de rollback: `HostClock::start(SystemWall, Boottime, ledger)` usa marca d'água alta persistida (`clock::observe`) e ack do operador; rollback não reconhecido (`clock.is_blocked()`) bloqueia a inicialização. `approval-server/src/main.rs` — `run`; `broker/src/lib.rs` — módulo `clock`.
5. Listener só em loopback: Hyper HTTP/1 em `127.0.0.1`, checagem exata de `Host` e `Origin`, CSP sem script inline, sessões de leitura de no máximo 15 minutos. `approval/src/listener.rs` — `ApprovalListener`; `approval/src/lib.rs` — módulo `listener`.
6. Sessão de leitura nunca autoriza mudança de estado: sessões passkey de leitura (≤ 15 min, D-044 Z1..Z4) nunca autorizam mutação; toda mudança passa por cerimônia com desafio de uso único registrado no ledger. `approval/src/lib.rs` — doc do módulo.
7. Backend isolado do SQLite: o crate `approval` nunca linka o ledger; a produção abre `SqliteLedger::open(path)?.with_approval_channel(...)` no binário irmão. `approval/src/lib.rs` — módulo `backend`; `approval/src/backend.rs` — `LedgerBackend`.
8. Broker como único caminho para efeitos governados: reverifica o ingresso selado, re-decide no uso pelo kernel puro, consome grants de aprovação de forma atômica e de uso único, emite e verifica permits (fingerprint, MAC, expiração), e nunca re-despacha depois de incerteza — no máximo um dispatch por chave de idempotência. `broker/src/lib.rs` — doc do crate; módulos `execute`, `grants::GrantService`, `permit`.
9. Construtores confiáveis confinados: verificados por testes que restringem a construção de respostas de verificador, registros de enrollment e linhas armazenadas ao crate `writ-approval`, ao ledger SQLite e a código de teste. `broker/src/lib.rs` — doc; `broker/tests/trusted_constructors.rs`.
10. Contenção de jobs no Linux: jobs rodam como `writ-job` (nunca como `writ`), via launcher root único por conexão (`launch.sock`), helper fixo `writ-cgroup-exec`, bubblewrap privado com perfil `writ-bwrap/1`, subtree de cgroups delegada, gate writer nunca fechado antes de kill verificado, fdplan (`F_DUPFD_CLOEXEC >= 10`), verificação de pid por kuid e imagem pinada, checagens de resíduo por launch. `containment/src/lib.rs` — doc do crate; módulos `cgroup`, `gate`, `fdplan`, `identity`, `residue`, `bwrap`, `launcher`.
11. Sandbox local sem contenção é declarado como tal: `LocalProcessSandbox` é o executor não contido no lado do `writ`; garantias só são reportadas enquanto a prontidão é verificada. `broker/src/lib.rs` — módulo `process`; `containment/src/lib.rs` — doc do `client`.
12. Encerramento gracioso limitado: primeiro sinal para de aceitar trabalho (novos pedidos recebem `503 stopping`), drena por `--drain-seconds` (1..30, padrão 10), segundo sinal sai com status 4, prazo rígido (drenagem + 5 s) com status 5; nada comprometido é reescrito. `approval-server/src/main.rs` — `run` / `control.stop_accepting_work`; `approval-server/src/shutdown.rs` — `arm`.
13. Sinais registrados antes de abrir o ledger; verificação de consistência do listener depois do bind (origem e RP id têm que bater). `approval-server/src/main.rs` — `main` e `run`.
14. Segurança de benchmarks destrutivos: scripts que apagam o grafo recusam execução sem `--run` no topo do arquivo (antes de imports pesados), exigem instância marcada descartável, recusam wipe com nós graph-first e fazem snapshot/restauração exata em `finally`. `benchmarks/scale_benchmark.py` — guard do `main`; `benchmarks/_corpus_safety.py` — `assert_safe_to_wipe`, `snapshot_graph`, `restore_full_corpus`; `benchmarks/run_benchmarks.py` — skip de módulo.
15. Identidade de sessão nunca adivinhada: scripts de gate/auditoria exigem `--session` ou variável de ambiente; o fallback `/tmp` foi removido com justificativa no código; valores do operador chegam ao Python por ambiente (`WRIT_GATE_DIR`, `WRIT_SESSION`), não por interpolação. `bin/check-gates.sh` — bloco de validação de `SID`; `bin/audit-region.sh` — bloco "NO POINTER FALLBACK".
16. Orçamentos de desempenho como portões com slack justificado: metas pass/fail, re-medição exigida antes de apertar e escala explícita para runners lentos (`WRIT_BENCH_BUDGET_SCALE`) com o motivo documentado. `benchmarks/bench_targets.py` — `COLD_START_BUDGET_S`, `INTEGRITY_BUDGET_MS`, `_BUDGET_SCALE`.

## Mecanismos que valem para o zylos

**1. Aprovação humana por passkey WebAuthn em loopback.**
- Onde: `approval/src/listener.rs` (`ApprovalListener`), `approval/src/verifier.rs` (`PasskeyVerifier`), `approval/src/backend.rs` (`LedgerBackend`), `approval-server/src/main.rs` (`run`).
- Por quê: o zylos aprova ações perigosas pelo cockpit hoje (F15, 15.8). Um canal local que exige passkey com user verification, cerimônias de uso único ligadas à operação, sessão de leitura separada da mutação e respostas genéricas é mais forte que token de chat: phishing de decisão fica muito mais difícil.

**2. Sessão de leitura ≠ autorização de mutação.**
- Onde: `approval/src/lib.rs` — doc do módulo `listener`.
- Por quê: separa "ver o pedido" de "aprovar o pedido". No zylos, impede que uma sessão de navegador aberta aprove qualquer coisa — cada mutação exige cerimônia nova vinculada ao alvo.

**3. Clock confiável com marca d'água persistida e recusa de rollback.**
- Onde: `broker/src/lib.rs` — módulo `clock` (`TrustedClock`, `HostClock`, `observe`); `approval-server/src/main.rs` — `clock.is_blocked()`.
- Por quê: idempotência, recibos e expiração de aprovações (32.4, 35.1, 15.6) dependem de relógio confiável. Recusar subir com rollback não reconhecido evita reuso de aprovações expiradas e recibos com tempo falso.

**4. Grant de aprovação de uso único com consumo atômico e never-redispatch.**
- Onde: `broker/src/lib.rs` — `grants::GrantService`, `permit`, `execute`.
- Por quê: complementa o 32.4 do zylos: um grant consumido atomicamente na transação de reserva e a regra "nunca re-despachar depois de incerteza" fecham o buraco de ação duplicada que a chave de idempotência sozinha não fecha.

**5. Contenção de processos com launcher root, cgroups e bubblewrap.**
- Onde: `containment/src/lib.rs` — `cgroup`, `gate`, `launcher`, `fdplan`, `identity`, `residue`.
- Por quê: o plano do zylos tem sandbox nativo Linux (17.11, Landlock), mas não tem a ideia de "job roda como usuário próprio via launcher root único por conexão, com kill verificado antes de fechar o gate e checagem de resíduo depois". É um degrau acima em isolamento para execução de código (17.x).

**6. Encerramento gracioso com contrato de códigos de saída.**
- Onde: `approval-server/src/main.rs` — `run`; `approval-server/src/shutdown.rs` — `arm`.
- Por quê: o zylos tem daemon e supervisor (F20, 20.1). O padrão "503 para trabalho novo → drena → status 4/5 em sinal duplo/prazo" é diretamente reutilizável no gateway.

**7. Configuração fail-closed por linha de comando.**
- Onde: `approval-server/src/lib.rs` — `ServerConfig::from_args`, `ConfigError`.
- Por quê: padrão pequeno e copiável para binários do zylos: validar tudo antes de abrir banco ou bindar porta, sem default silencioso.

**8. Identidade de sessão nunca inferida + parâmetros por ambiente em shell.**
- Onde: `bin/check-gates.sh`, `bin/audit-region.sh`.
- Por quê: o zylos tem coordenador com vários agentes no mesmo repositório (31.x, 34.3). "Estado por sessão, sem fallback para a última vista" é exatamente o tipo de erro que gates e locks do zylos ainda podem cometer.

**9. Guardas de operação destrutiva com recusa, snapshot e restauração exata.**
- Onde: `benchmarks/_corpus_safety.py`, topo de `benchmarks/scale_benchmark.py` e `run_benchmarks.py`.
- Por quê: modelo para migrações e ferramentas de manutenção do zylos: recusa antes de qualquer efeito, snapshot byte-exato, restauração em `finally`.

## O que já existe no plano do zylos

- Aprovação única e rota única: F15 (15.1–15.9), incluindo 15.8 (aprovação fora do cockpit) e 15.6 (expiração). O requisito existe; o canal passkey não.
- Encerramento limpo: 18.7 (tratamento de sinal no `main.rs`) já cobre parte do mecanismo 6; os códigos de saída 4/5 e o 503 de "parando" são refinamento, não duplicação.
- Idempotência e recibos: 32.4 (chave, claim atômico, estado de resultado desconhecido) já cobre o núcleo do mecanismo 4 — o refinamento do writ é o consumo atômico do grant dentro da transação e o never-redispatch explícito; 35.1 cobre recibos HMAC.
- Assinatura e anti-replay: 35.4 (Ed25519) — diferente de WebAuthn, sem duplicação.
- Sandbox nativo: 17.10–17.12 e 32.5 — Landlock+seccomp já está no plano; a contenção do writ (cgroups + bwrap + usuário dedicado) complementa, não duplica, mas o 17.11 é o item existente.
- Headers de segurança e CSP: 18.6 já cobre o cockpit servido.
- Subagentes e coordenação: 37.13 e 34.3 tangenciam o mecanismo 8, mas não registram a regra "sem fallback de identidade".

## O que construir no zylos (como e por quê)

**A. Canal de aprovação local por passkey (crate `zylos-approval-passkey`).**
- Como: binário irmão do gateway (como o writ faz com `writ-approval-server`): listener loopback Hyper, `webauthn-rs` com RP id `localhost`, cerimônias begin/finish ligadas à operação e ao alvo, sessão de leitura de 15 min sem poder de mutação, respostas genéricas de recusa, limites de conexões/cerimônias. Integrar ao `zylos-approval` como verificador adicional ao lado do cockpit e do Telegram (15.8). Separar o SQLite do listener, como o writ faz.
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
| F39.48 | P1 | 5–7 d | Aprovações de alta consequência assinadas por passkey na própria máquina, sem depender do navegador do cockpit | E2E: aprovar e recusar pedido via cerimônia WebAuthn em `127.0.0.1`; sessão de leitura de 15 min não consegue mutar; recusas devolvem resposta genérica idêntica |
| F39.49 | P1 | 3–4 d | Recibos, expirações e agenda sobrevivem a rollback de relógio: o sistema recusa/acknowledga em vez de confiar cegamente | Teste: persistir marca d'água, rebobinar `BOOTTIME` simulado, subida bloqueada sem ack; com ack explícito, sobe e registra no livro |
| F39.50 | P2 | 2–3 d | Parar o gateway/daemon distingue parada limpa de interrupção e de prazo estourado; o supervisor reinicia só quando deve | Teste: SIGTERM → 503 nas rotas de trabalho, drenagem conclui → status 0; segundo sinal → status 4; prazo estourado → status 5 |
| F39.51 | P2 | 1–2 d | Ferramentas de manutenção do zylos nunca apagam dados sem recusa prévia, snapshot exato e restauração garantida | Teste: comando destrutivo sem flag de confirmação recusa antes de efeitos; snapshot restaura o estado byte-equivalente em `finally` |

## Licença e riscos de reaproveitamento

- Licença MIT detectada: uso e adaptação livres, com atribuição no `THIRD-PARTY-NOTICES.md`.
- Dependência chave: `webauthn-rs` — verificar licença e versionamento no `deny.toml` do zylos (13.9/19.3). O writ isola o SQLite num crate separado do listener; copiar essa separação facilita testes sem banco.
- Risco de transplante: o writ assume ledger próprio com canal de aprovação configurado por dentro; no zylos o equivalente é o `zylos-approval` + gateway, e a cerimônia precisa casar com o esquema de 15.1.
- A contenção do writ depende de launcher root e systemd socket unit (`launch.sock`) — no zylos, o daemon do F20 é o lugar natural, mas exige privilégio root para o launcher; avaliar degradação sem root antes de prometer no 17.11.

## Recomendação (uma linha)
Aprove F39.48 e F39.49 primeiro (passkey local e clock antirrollback), com F39.50 como emenda pequena ao 18.7 e F39.51 como padrão de engenharia para as ferramentas de manutenção.

---

Correções feitas (nada mais foi alterado): (1) a âncora `approval/src/listener.rs` — `MAX_SESSION_SECONDS` no mecanismo 2 foi retirada, pois o símbolo não aparece nos arquivos mostrados; o fato de 15 minutos permanece ancorado à doc do módulo em `approval/src/lib.rs`. (2) `CTRL_BREAK_EVENT` foi retirado da menção ao item 18.7 do plano (símbolo não aparece nos arquivos mostrados); a referência ficou como "tratamento de sinal no `main.rs`". (3) `resultado_desconhecido` foi retirado da menção ao item 32.4 do plano (símbolo não aparece nos arquivos mostrados); ficou como "estado de resultado desconhecido".

## Auditoria independente

Veredito da auditoria: APROVADO COM RESSALVAS

1. Toda âncora a arquivo com conteúdo exibido bate: `ServerConfig::from_args` (fail-closed, porta 0 recusada, drain 1..30), `main.rs` (`run`, `clock.is_blocked()`, códigos 2/4/5, sinais antes do ledger), docs de `broker/src/lib.rs` e `containment/src/lib.rs`, `check-gates.sh`/`audit-region.sh` (sem fallback de sessão, env em vez de interpolação), `bench_targets.py`, `scale_benchmark.py`, `_corpus_safety.py` — afirmações confirmadas literalmente.
2. Ressalva: âncoras para arquivos presentes na árvore mas sem conteúdo exibido (`approval/src/listener.rs`, `verifier.rs`, `backend.rs`, `shutdown.rs`, `broker/tests/trusted_constructors.rs`) não puderam ser verificadas linha a linha; os docs de `approval/src/lib.rs` e `main.rs` corroboram o essencial (loopback Hyper, 15 min, never-redispatch,trusted constructors), mas são evidência indireta.
3. Ressalva menor: item 5 diz "CSP sem script inline"; o código mostra apenas "strict Content-Security-Policy" — a cláusula "sem script inline" não está nos trechos exibidos.
4. Sem duplicação indevida: o relatório identifica corretamente que 18.7, 32.4, 17.10–17.12, 18.6 e 35.4 já existem no índice e classifica os itens F39 como refinamento, não como novidade absoluta; a menção a "itens novos começam em F39" é consistente com o índice.
5. Itens 18.7, 15.8, 15.6, 31.5, 32.15, 34.3, 37.13, 13.9/19.3 citados existem no índice do plano; a correção que retirou `resultado_desconhecido` e `CTRL_BREAK_EVENT` é honesta (símbolos de fato não aparecem no material).
6. Prioridades plausíveis: F39.48 (passkey) preenche lacuna real da F15 (o requisito 15.8 existe, o canal não); F39.49 (antirrollback) não tem equivalente no plano — P1 justificado; F39.50/F39.51 como P2 é proporcional.
7. Nota: `THIRD-PARTY-NOTICES.md` e `LICENSE` existem na árvore, mas o texto MIT não foi exibido — a declaração de licença está não verificada, porém coerente com a estrutura do repositório.

## Conferência automática das âncoras

18 caminhos citados; todos encontrados na árvore do repositório. 50 símbolos citados; todos achados nos arquivos lidos. Houve um passe de correção das âncoras.
