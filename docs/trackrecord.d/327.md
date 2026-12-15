### 2026-12-15 — F57.15: a fila fala num comentário só, editado no lugar

- 🟡 **57.15 comentar pouco** — `zylos_prs::conversa::falar` liga as regras puras do #278 à forja:
  `Forja::comentarios_com_autor` (todas as páginas) e `Forja::editar_comentario` (PATCH no GitHub).
  Os avisos da fila de merge (check vermelho, ZERO-RUN, culpado do lote, conflito) agora usam um
  comentário só por PR, marcado e editado no lugar; se o dono (`logins_victor`) falou depois, a
  fila fica quieta. O comentário do marcador de revisão (F56.6) segue à parte, de propósito. Só é
  editado o comentário que começa com a marca e não é de um dono (achado da revisão Opus).
  Testes: `falar_cria_um_comentario_edita_e_cala_quando_o_dono_fala`,
  `comentario_do_dono_com_a_marca_nao_e_editado`; zylos-prs 242/242. Falta: a porta do GitHub
  (F43) usar `falar` nas respostas e fechar issue só com a correção numa versão (`pode_fechar`).
- Processo: rascunho MiMo-V2.6-Pro, simplificador GLM-5.3 (só recuo), revisão Opus 5.5 (3 achados
  lidos; 2 aplicados: marca de dono não é editada, lista com todas as páginas; o terceiro, forja sem
  os métodos novos criar comentário toda vez, é o comportamento de antes e só vale para forjas de teste).
