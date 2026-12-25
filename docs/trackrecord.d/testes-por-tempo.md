### 2026-12-25 — F79.13/F39: três testes que falhavam por tempo eram defeitos

- 🟡 79.13: o recado entre projetos é gravado junto com o cartão, e o sim dado na hora não o perde mais (`sim_dado_na_hora_ainda_entrega_o_recado`). Falta repetir no Windows.
- 🟡 Modelo reserva: quem tem reserva não fica mais de 1 s na fila de um provedor que está recusando pedidos (`com_reserva_nao_fica_na_fila_do_provedor_fora_do_ar`, `quem_tem_reserva_nao_espera_o_provedor_que_recusa`). Falta repetir no PC.
- 🟡 25.1f: o ambiente isolado já nasce com a pasta de trabalho; antes, um comando enviado logo após a criação podia não encontrá-la (`comando_logo_apos_criar_encontra_a_pasta_de_trabalho`, com Docker de verdade).
- Escrito por Claude Opus 5.6, revisado por Fable 5.2 e simplificado por GPTAstra (`claude-gpt-6.3-astra`), os dois pela GhostCLI. Da revisão entrou o teste `uma_recusa_so_nao_manda_para_a_reserva`; os outros achados foram conferidos no código. Limite aceito: duas ou mais recusas seguidas, sem nenhum acerto no meio, podem levar à reserva até o fim daquela execução, como já valia para o modelo que cai.
