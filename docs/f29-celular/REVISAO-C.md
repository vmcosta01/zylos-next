# Revisão do lote C (juiz ≠ autor)

Juiz: GPT-6-Astra pela GhostCLI, rodado no PC do Victor (`.ghost/rodar.ps1`), sobre o diff `d4c1e41..9af2c77`. GLM-5.3 estourou o tempo (20 min) e não respondeu. Veredito do juiz: **REPROVADO**, 6 achados. Cada achado foi conferido no código antes da decisão.

| # | Severidade (juiz) | Achado | Decisão |
|---|---|---|---|
| 1 | crítico | Junto com uma pergunta, a ação no celular rodaria na retomada sem aprovação | **Não procede.** `responder` chama `exigencia_do_alvo` e devolve "Não executada (...): pede aprovação" sem executar; o último bloco de `aparelho_real_pede_aprovacao` prova (a ação não roda e o resultado é erro) |
| 2 | alto | Corrida entre conferir e agir: sem serial, a aprovação viu um emulador e o `adb` pode mandar a ação para um celular ligado depois | **Corrigido.** `escolher` fixa o serial do único aparelho ligado; numa ação, se ele for celular de verdade, recusa e pede `aparelho: "<serial>"`, que passa pela aprovação com esse serial. Teste `sem_serial_o_alvo_fica_fixo_e_celular_real_precisa_do_argumento` |
| 3 | alto | `mobile.captura` não pede aprovação num celular de verdade | **Mantido pelo plano.** E1 cobre ações; ler (`tela`, `captura`) não muda nada no aparelho. O vazamento da captura é tratado por I1 (campos sensíveis e egress). Fica registrado para a auditoria isolada |
| 4 | alto | `ParearWifi` não compila (struct sem `d`) | **Não procede.** A macro `ferramenta!` gera `struct { perfil, d: Arc<Dispositivo> }`; `cargo check --workspace` e os testes passam |
| 5 | médio | Mensagem de endereço inválido só cita IPv4 | **Corrigido.** A mensagem agora cita 169.254.x, fc00::/7 e fe80::/10. O próprio juiz confirmou que a máscara está certa |
| 6 | baixo | `AparelhoAdb` sem uso | **Mantido.** É o nome do PLANO (29.C1) e a 29.F usa os dois lados do trait |
