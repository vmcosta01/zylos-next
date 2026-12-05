VEREDITO: reprovado

1. **`crates/zylos-medicao/src/estatistica.rs`, linha 27**
   `quartis` ainda usa `partial_cmp(...).unwrap_or(...)` em vez de `total_cmp`. O item 1 pedia para ordenar com `total_cmp` depois de filtrar, e isso vale para todas as ordenações do módulo.
   Correção: substitua por `v.sort_by(|a, b| a.total_cmp(b));`.

2. **`crates/zylos-medicao/src/portao.rs`, linha 309**
   O match `_ => 2` no final de `principal` não imprime mensagem de uso quando o subcomando é desconhecido (ex: `args = ["foo"]`). O item 8 exige mensagem de uso junto com o código 2.
   Correção: adicione `eprintln!("Uso: zylos-medicao <classe|julgar> [opcoes]");` antes do `2`.

3. **`crates/zylos-medicao/src/portao.rs`, linhas 246–251**
   A verificação de estabilidade da baseline (`verificar_estabilidade(db)`) insere o erro no resultado e dá `continue`, pulando a comparação de medianas. Se a baseline for instável mas o bench atual estiver ok, o bench é marcado como falha sem diferenciar qual lado é instável. Isso não é um bug fatal, mas viola a intenção original de julgar regressão apenas sobre amostras estáveis. Considere registrar qual lado falhou ou ajustar a lógica se o comportamento esperado for comparar mesmo assim.
   Correção curta: se a baseline for instável, o bench atual não pode ser aprovado; o código atual já reprova, mas o motivo fica ambíguo.