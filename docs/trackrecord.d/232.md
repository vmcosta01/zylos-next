### 2026-12-10 — F39 grupo A (final): F39.25 segunda tentativa literal do resumo e break-even da compactação preventiva

- ✅ F39.25: um resumo que perde demais ganha uma segunda tentativa literal. Se ela também falhar, o texto segue arquivado. Os testes `resumo_ruim_ganha_segunda_tentativa_literal` e `resumo_que_inventa_e_recusado_e_o_texto_fica_arquivado` cobrem os dois casos.
- ✅ Break-even (F39.19): entre 80% e 90% do contexto, a compactação só roda se `vale_reescrever` disser que compensa; acima de 90%, roda sempre. Os testes estão em `testes_break_even`. `ZYLOS_BREAK_EVEN=0` desliga.
- Revisão: Opus 5.5 na GhostCLI, em conversa nova. Aplicados: guardar a fidelidade das duas tentativas (`fidelidade_primeira`) e subir o teto do resumo literal para 4 mil caracteres.
- Recusados:
  - "Guarda `textos.is_empty()` invertida": o padrão `(.., false)` casa justamente quando há textos, então está certo.
  - "`chamadas_modelo` não é contador de passos": é o mesmo contador que o laço compara com `max_passos`.
  - "O teste depende de ordem estocástica": o `Roteiro` devolve as respostas em ordem fixa.
- 🟡 Pendente: medição numa execução real (precisa do PC do Victor).
