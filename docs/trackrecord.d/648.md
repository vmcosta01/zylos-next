### 2026-12-28 — Conferência na hora de criar: planilha, gráfico e minuta

Aprovado pelo Victor em 28/12, a partir do estudo do `Bndrwe/bob`, em que quem cria a peça
recebe a conferência dela na própria resposta.

- 🟡 `planilha.escrever` devolve as células com erro da planilha inteira, com endereço, valor e
  fórmula (até 15, e a conta das demais). Uma escrita que quebra outra aba também aparece.
- 🟡 `planilha.grafico` passa pela mesma conferência dos outros desenhos SVG. Ela achou um
  defeito do próprio gráfico: com 12 ou mais nomes compridos, os rótulos se sobrepunham. Agora
  entra só o rótulo que cabe, e a legenda usa duas linhas quando tem mais de 4 nomes.
- 🟡 `contrato.montar` e `zylos contrato montar` releem o Word que gravam e contam o que a
  conferência mecânica achou, com o número da cláusula: valor que não bate com o extenso,
  anexo citado que não existe. As lacunas da proposta continuam só em "Faltam na proposta".

Evidência: testes em `zylos-planilha`, `zylos-ferramentas` e `zylos-minutas`, com casos certos
(sem aviso) e errados. Falta o uso com modelo real.
