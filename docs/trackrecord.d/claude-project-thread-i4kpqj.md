### 2026-12-25 — F14/F15/F28/F34/F36/F38/F39/F45/F63/F65/F71/F79: peças prontas que não estavam ligadas (defeitos 175 a 186)

- 🟡 63.11 e 79.16: cópia de segurança e resumo da manhã ligam, mudam e desligam na tela Preferências; a cópia nasce ligada, uma por dia, com 7 guardadas (`agenda_com_padrao_ligado`, `conferir_recusa_valores_fora_do_intervalo`). Falta repetir no PC.
- 🟡 15.1: o pedido de aprovação guarda e mostra o porquê, o nível de risco e o canal, na tela e na linha de comando (`pedido_de_bot_guarda_risco_regra_e_canal`, `rota_unica_lista_mostra_e_decide`). Falta repetir no PC.
- 🟡 38.7: "não proponha de novo X", dito na conversa, guarda a ideia como recusada; a tela Evolução lista e desfaz (`vetar_pela_conversa_guarda_e_devolve_o_assunto`, `vetos_cria_lista_e_retira`). Falta repetir no PC.
- 🟡 39.37: responder a uma tarefa antiga do Claude Code ou do Codex retoma aquela sessão (`com_retomada_responde_a_bot_sem_linha_propria`, `delegar_normal_traz_linha_retomada`). Falta repetir no PC.
- 🟡 36.1, 36.7 e 36.8: no laço de melhoria, o avaliador não sabe quem propôs, o que está fora do limite do manifesto não é avaliado, e o modo sai do domínio (`avaliador_so_ve_id_cego_e_proponente_cego`, `candidato_acima_do_limite_do_manifesto_nao_e_avaliado`). Falta repetir no PC.
- 🟡 14.5: o livro de provas guarda quem pediu, e `zylos evidencias trocar-chave --sim` troca a chave (`rotacionar_troca_a_chave_e_a_cadeia_continua_valida`). Falta repetir no PC.
- 🟡 34.11, 34.22, 28.9, cotas e importar conversa: ganharam tela. Falta conferir na tela.
- 🟡 14.6: dados pessoais são cobertos no rastro que vai a um coletor de fora (`mascarar_para_fora_tira_dados_pessoais_e_mantem_ids`). Falta repetir no PC.
- 🟡 38.8: resposta repetida do juiz é reaproveitada, e o guardado velho sai sozinho (`podar_apaga_so_o_velho`). Falta repetir no PC.
- 🟡 Defeito 185: o segredo do webhook some para quem só lê; a auditoria volta quando o banco volta; `https://` na rede interna exige `rede_interna = true` (`rede_interna_so_com_opt_in`). Falta repetir no PC.
- 🟡 34.17b: a busca de modelos na rede mostra o que a máquina tem e que modelo local cabe nela. Falta repetir no PC.
- 🟡 45.14: o coordenador faz o questionário do projeto uma vez só e grava as respostas (`questionario_vai_no_pedido_e_so_se_pergunta_uma_vez`). Falta repetir no PC.
- 🟡 65.18: modo de resposta direta no chat e nos canais, com botão em Preferências (`sem_cerimonia_tira_a_abertura_mas_nunca_esvazia`). Falta repetir no PC.
- 🟡 65.21: `zylos comparar-telas` compara duas fotos por zonas (`grade_valida`). Falta repetir no PC.
- 🟡 71.25 e 71.30: a nota de cada mudança entra no teto diário da evolução (`notar_mudanca_com_json_invalido_cobra_os_tokens`, `reservar_acima_do_teto_devolve_none`). Falta repetir no PC.
