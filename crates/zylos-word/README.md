# zylos-word

Contratos em Word (.docx) sem perder nada (F83.1, 83.2 e 83.3). Sem rede, sem modelo e sem Word.

- `ler_texto`: o contrato com o que foi incluído, excluído e movido (por quem e quando),
  comentários, notas, texto oculto e os números automáticos das cláusulas.
- `edicao::editar`: devolve o arquivo com trocas, inclusões, exclusões e comentários marcados em
  nome de alguém, e uma cópia limpa. As marcas dos outros não mudam, e recusar as nossas devolve o
  original. Mudança que troca o número das outras cláusulas é recusada, salvo pedido.
- `comparar` e `alertas`: o que mudou entre duas versões sem marcas, com destaque para número,
  prazo, negação e obrigação.
- `novo::de_texto`: um .docx novo a partir de texto, com as lacunas em amarelo.

Os arquivos de `tests/dados` são fictícios. Os resultados esperados `-aceito.txt` e
`-recusado.txt` foram gerados uma vez pelo LibreOffice, que serve de conferência independente.

Limites conhecidos: não muda texto dentro de campos, notas, cabeçalhos e caixas de texto (recusa e
diz por quê) e não lê .doc antigo.
