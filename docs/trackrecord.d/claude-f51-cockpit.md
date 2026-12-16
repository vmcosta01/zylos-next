### 2026-12-16 — F51.5/51.6 no cockpit e limite do clone de skills

- 51.5 🟡 cartão "Importar skill de um repositório" na aba Skills: prévia (instruções, ferramentas, licença, varredura, scripts, avisos) antes de instalar; skill bloqueada não tem botão; copyleft pede a caixa marcada. Rota admin `POST /api/v1/skills/importar` (só URL https, sem usuário ou senha na URL; instala só com a impressão da prévia; uma importação por vez). Evidência: `importar_mostra_previa_e_so_instala_com_a_impressao_certa`, `corpo_da_previa_e_da_instalacao`.
- Limite do clone: `ZYLOS_SKILLS_CLONE_MAX_MB` (padrão 200 MB); clone maior é apagado e recusado, na CLI e no gateway. Evidência: `teto_do_clone_le_o_ambiente`, `tamanho_para_no_teto_e_pasta_local_so_quando_aceita`.
- 51.6 🟡 seção "Fila de revisão dos PRs" na aba Evolução, lida de `GET /api/v1/prs/metricas` (medianas por risco e quem precisa de você). Evidência: `metricas_da_fila`, `celulas`.
- Falta: conferir as telas no navegador e uma rodada real no PC.
