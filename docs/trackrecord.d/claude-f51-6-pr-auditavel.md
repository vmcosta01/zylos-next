### 2026-12-16 — F51.6: PR auditável e fila de revisão medida

- 51.6 🟡 PR aberto pelo zylos (trilha D e lições da semana) leva o bloco `zylos:auditavel` com plano, hash da evidência (SHA-256 dos arquivos escritos) e risco (alto para superfície ou teste, baixo só texto, médio o resto). Evidência: testes `corpo_gerado_tem_os_tres_campos_e_volta_igual`, `risco_pelos_arquivos`, `hash_nao_depende_da_ordem_e_muda_com_o_conteudo`.
- Fila de revisão medida a cada rodada (`Estado.medidas`): abertura → 1º comentário, tempo na fila, rodadas; histórico podado em 300 PRs; `zylos prs metricas` mostra as medianas por risco. Evidência: `metrica_sobre_prs_de_exemplo`, `medir_guarda_risco_fila_e_saida`, `poda_deixa_os_que_sairam_por_ultimo_e_os_abertos`.
- O resumo diário só cita na parte "Precisa de você" PR de risco alto ou na fila acima do maior tempo do histórico (com 5 PRs de histórico ou mais). Evidência: `aviso_so_para_risco_alto_ou_fila_acima_do_historico`.
- Falta: painel no cockpit (hoje só CLI e resumo diário) e uma rodada real na fila do PC.
