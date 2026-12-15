### 2026-12-15 — F58: o que faltava em 58.2, 58.3, 58.5 e o recibo do 58.14

Trocar na tabela da F58 (e no resumo por fase: F58 passa a 8 ✅ / 7 🟡):

- **58.2** 🟡 → ✅ Selo no cockpit. O evento `RUN_FINISHED` do fluxo AG-UI (`zylos_agente::agui`) leva `selo_verde` e `selo` calculados de `e.contaminacoes`. O painel ao vivo do cockpit mostra o selo na barra ("selo verde" ou "contaminado", texto completo no `title`) e a resposta guardada na conversa ganha a linha "⚠ Selo: contaminado: ..." (o verde não acrescenta nada). Testes: `agui` (fim com selo verde) e `selo_contaminado_fica_na_resposta_e_o_verde_nao` (cockpit).
- **58.3** 🟡 → ✅ Os dois pendentes:
  - PR de reversão aberto pela fila agora começa pelo bloco "o que o Victor precisa olhar": `corpo_da_reversao` usa `olhar::gerar` sobre os arquivos de `sha^1..sha` (`Repositorio::arquivos_mudados`, `git diff --name-only`). Sem a lista, o bloco pede a leitura do diff inteiro (e o job `olhar` do CI fica vermelho se a reversão mexer em superfície, o que força uma pessoa a olhar). Teste `reversao_traz_o_bloco_olhar`.
  - Mexer na superfície reabre os achados: um achado dado como resolvido guarda o head do PR (`Estado.achados_resolvidos`). Antes de cada revisão, `revisao::reabrir_por_superficie` confere o que mudou desde aquele head; se algum arquivo é superfície (`olhar::e_superficie`), ou se não dá para saber, o achado volta para `achados_abertos` e bloqueia de novo. Só código no meio: segue resolvido a partir do head novo. Testes `mexer_na_superficie_reabre_o_achado_resolvido` e `sem_saber_o_que_mudou_reabre_por_seguranca`.
- **58.5** 🟡 → ✅ Histórico do cockpit: `GET /threads/:id/messages` devolve o texto passado por `tela::limpar` (o banco e a exportação guardam o original). Teste `historico_sai_limpo_para_a_tela` ("✔ PASS" falso via `ESC[2K\r` e bidi neutralizados).
- **58.14** 🟡 → ✅ O job noturno "Prova formal (anneal)" rodou verde no master (run de 2026-12-14 23:51 UTC, commit b97cab05).

Rascunho: GLM-5.3 pela GhostCLI (uma conversa nova por tarefa). Simplificador: DeepSeek V4.1 Flash (uma sugestão aplicada, o resto era só formatação). Revisão por outro modelo: MiMo V2.6 Pro, 4 achados, nenhum real (o painel ao vivo é criado de novo a cada execução; limpar também a mensagem da pessoa só muda a tela; selo no `RUN_ERROR` e reabertura fora da revisão de código não mudam a decisão de entrada).

Testes rodados na nuvem: `cargo test -p zylos-prs --lib` (todos verdes), `-p zylos-agente --lib agui`, `-p zylos-cockpit --lib execucao_ao_vivo`, `-p zylos-gateway --lib threads_api`; clippy sem erros em zylos-prs e zylos-agente.

Sobra da F58 (continua 🟡): 58.1/58.4 uso real no PC; 58.8 próximos catálogos (aprovação e sandbox); 58.9 e 58.10 uso real; 58.11 regra de duas fontes e polaridade dupla; 58.12 Miri no índice do RAG.
