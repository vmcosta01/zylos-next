### 2026-12-24 — F70: explicar falhas com prova (12 itens)

Ideias do NVIDIA AutoFA (Apache-2.0), reescritas em Rust em `crates/zylos-agente/src/julgamento/` e `coorte.rs`; nenhum trecho foi copiado. Todas as provas abaixo usam modelo falso: falta julgar execuções reais com um modelo de verdade no PC (aceite: `POST /api/v1/julgamentos` numa execução que deu certo, numa que falhou e numa sem rastro, conferindo as citações à mão).

- 70.1 ✅ `coorte.rs`: o id sai da semente e do conteúdo, não da ordem; o experimento sorteia `tarefas` por `semente` e o resumo diz quantas mediu (`mesma_semente_repete_o_sorteio_e_a_cobertura_diz_o_que_faltou`). O portão recusa comparar tarefas diferentes (`tarefas_diferentes_nao_se_comparam`).
- 70.2 ✅ `evidencia.rs`: só entram os campos copiados de propósito, mascarados (`campo_nao_permitido_nao_muda_a_evidencia`, `gabarito_aninhado_some`, `so_rastro_sem_desfecho_nem_resposta`).
- 70.3 ✅ `janelas.rs`: tarefa e desfecho em toda janela, com faixas lidas, omitidas e cortes (`sem_janela_do_meio_juntar_omite_exatamente_ela`). Ficou num módulo próprio, e não dentro de `rastro.rs::Fatia`, que segue servindo a tela.
- 70.4 ✅ `prova.rs`: sem prova dá "insuficiente" sem chamar o modelo e fora da taxa (`sem_rastro_nao_gasta`, `janela_que_falhou_deixa_a_leitura_incompleta`).
- 70.5 ✅ `rubrica.rs` + `rubricas/cumpriu-a-tarefa.toml`: assinatura por conteúdo e `equivalentes`. No laço noturno, nota de outra medição não chega ao propositor (`nota_de_outra_medicao_nao_chega_ao_propositor`).
- 70.6 ✅ `veredito.rs`: a conclusão sai dos critérios obrigatórios e um refutado decide (`refutado_vence_falta_de_prova_anterior`).
- 70.7 ✅ `trapaca.rs`: histórico do git, arquivo de resposta e teste que já existia, com a foto tirada antes do primeiro passo; o que a tarefa pede não acusa (`comando_encadeado_e_codigo_tambem_contam`, `o_que_a_tarefa_pede_nao_e_trapaca`).
- 70.8 ✅ Vitória suja fora do portão, dos experimentos e do otimizador, com número próprio no painel e em `/api/v1/custos` (`vitoria_suja_nao_deixa_o_candidato_entrar`, `vitoria_suja_nao_conta_e_aparece_a_parte`).
- 70.9 ✅ Citação com passo e hash, uma rodada de reparo, e o que continuar errado vira "desconhecido" (`citacao_inventada_volta_uma_vez`, `rebaixar_nao_deixa_afirmacao_sem_prova`).
- 70.10 ✅ O caso minerado leva até duas execuções parecidas que deram certo; contrato que as acusa é estreitado ou descartado (`caso_minerado_leva_controle_que_deu_certo`, `contrato_que_acusa_o_controle_reprova`).
- 70.11 ✅ `tipos_falha.rs`: 20 códigos com lado, contados do primeiro passo sem recuperação; substitui `portao.rs::classificar_falha`. O minerador só usa falha com lado `harness`.
- 70.12 ✅ `guarda.rs` e `POST /api/v1/julgamentos`: julgamento igual não é refeito, "insuficiente" não é guardado, e `so_estimar` dá o custo antes (`guardado_vale_para_a_mesma_rubrica_e_para_a_equivalente`, `tests/julgamentos_api.rs`).
