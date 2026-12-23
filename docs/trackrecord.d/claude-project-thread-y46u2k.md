### 2026-12-23 — F39.45: medição real de tokens e custo na rodada noturna

- 🟡 F39.45: o exemplo 23 (harness completo x mínimo) grava, com `ZYLOS_MEDICAO_SAIDA`, a
  entrada do `zylos-medicao sessao` (completo = zylos, mínimo = vanilla, uma tarefa por
  repetição); o noturno roda o medidor depois dos exemplos, põe `sessao.md` no resumo do job e
  no artefato `noturno-*` e só avisa quando o zylos erra. Conferido sem modelo real (roteiro):
  8 linhas por repetição, relatório gerado, saída 0. Falta: a primeira noite real com números.
