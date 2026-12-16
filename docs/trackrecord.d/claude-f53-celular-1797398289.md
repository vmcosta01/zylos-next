### 2026-12-16 — F53 (celular), primeiro lote: 53.2, 53.5, 53.6, 53.7, 53.10, 53.11, 53.12, 53.13

- 🟡 53.6 — Antes de tocar, `localizar_alvo` espera a tela assentar: 3 leituras iguais, a cada intervalo, por até 6 s. Depois procura o alvo de novo na tela parada. Teste `toque_espera_a_tela_assentar_e_usa_o_ponto_final`: um diálogo que sobe é tocado no ponto final, não no da primeira leitura.
- 🟡 53.2 — Já vinha da D4 (#217): dump repetido até 3 vezes, com o XML conferido inteiro. Na falha "idle state", cai no OCR.
- ⬜ 53.3 — Adiada para junto do 53.1. Com o `uiautomator`, a falha leva cerca de 11 s, então um cache de 750 ms nunca valeria; com o serviço de acessibilidade, vale.
- 🟡 53.7 — `mobile.tela {contendo}` devolve `→ valor: "..."`: o texto logo abaixo, alinhado, ou na mesma linha à direita. Funciona pela árvore e pelo OCR. Testes `valor_vem_abaixo_ou_ao_lado_do_rotulo` e `tela_contendo_traz_o_valor_junto_do_rotulo`.
- 🟡 53.10 — `mobile.deslizar painel_rapido`: dois puxões desde a borda de cima. Teste `painel_rapido_puxa_duas_vezes_da_borda_de_cima`.
- 🟡 53.11 — Um rótulo com interruptor na mesma linha (Switch, Toggle, CheckBox) é tocado no interruptor. Teste `rotulo_com_interruptor_na_linha_toca_no_interruptor`.
- 🟡 53.12 — Depois de tocar em OK, Salvar, Confirmar e parecidos, o resultado traz a tela nova e avisa se ainda há botão de confirmar. Teste `depois_do_ok_mostra_a_tela_e_avisa_do_dialogo_aberto`.
- 🟡 53.13 — `mobile.tocar` recusa o terceiro toque no mesmo alvo, no mesmo aparelho, entre os 6 últimos, quando os dois anteriores não mudaram a tela. Teste `terceiro_toque_inutil_no_mesmo_alvo_e_recusado`.
- 🟡 53.5 — Modo cuidadoso: ao concluir, se houve ação no celular, o zylos lê a tela e o verificador confere se ela mostra o pedido feito. Não usa shell nem oráculo da tarefa. Na primeira recusa, o agente recebe o motivo; na segunda, a execução falha com "sem evidência". Testes `conclusao_sem_prova_na_tela_e_recusada_e_depois_falha` e `conclusao_com_prova_na_tela_encerra`.
- Pendente: medir de novo as 10 tarefas da D4 no emulador do PC. Fica para quando o PC puder compilar e rodar o emulador, sem placa de vídeo e com no máximo 2 processos de compilação.
