### 2026-12-16 — F67 lote 1: controle do computador mais seguro (67.2, 67.3, 67.5, 67.7)

- ✅ 67.2 `Maquina::soltar_tudo` solta Ctrl, Alt, Shift, Meta e os três botões do mouse; `parar_tudo` chama em outra thread (o Esc não espera a ação em curso). Teste: `esc_para_a_execucao_e_recusa_o_resto`.
- 🟡 67.3 A barra do modo assistido nasce com `content_protected(true)` (no Windows vira `WDA_EXCLUDEFROMCAPTURE`, conferido no tao 0.37). Aceite: conferir no PC real que o print não mostra a barra (fim do projeto).
- ✅ 67.5 Trava de repetição: a 4ª ação idêntica seguida (clicar, tecla, digitar) na mesma execução é recusada; só conta ação que deu certo. Teste: `quarta_acao_igual_seguida_e_recusada`.
- ✅ 67.7 O rastro troca o texto digitado por "‹texto, N caracteres›". Teste: `rastro_nao_guarda_o_texto_digitado`.
- Rascunhos: GPTAstra (67.7) e MiMo-V2.6-Pro (67.5, 67.2) na GhostCLI; revisão por GLM-5.3 (achou que falha também contava na trava; corrigido).
