VEREDITO: reprovado

1. `crates/zylos-evolucao/src/tipo_memoria.rs`, linha 74: Pista ausente na lista de preferência. A spec exige `"wants ... always"`, mas o código usa apenas `"wants"`. Isso gera falsos positivos para qualquer frase com "wants".
Correção: substituir a busca simples por uma verificação que exija ambos os termos ou usar a pista composta `"wants"` combinada com validação de `"always"`.

2. `crates/zylos-evolucao/src/tipo_memoria.rs`, linha 75: Pistas ausentes na lista de correção. A spec exige explicitamente `"não é X, é Y"` e `"is not"`. O código usa apenas `"nao e"`.
Correção: adicionar lógica ou pistas que cubram o padrão de negação seguido de afirmação exigido.

3. `crates/zylos-evolucao/src/tipo_memoria.rs`, linhas 80-81: Falso positivo grave. Adicionar `"porque"` e `"caused by"` como pistas genéricas de descoberta faz qualquer frase com "erro porque..." (que deveria ser Problema) virar Descoberta indiscriminadamente, quebrando a regra de ambiguidade específica.
Correção: remover `"porque"` e `"caused by"` das pistas soltas e tratar a ambiguidade problema→descoberta apenas pela coocorrência de listas já existentes.

4. `crates/zylos-evolucao/src/tipo_memoria.rs`, linha 96: Lógica de ambiguidade incompleta. Só converte para Descoberta se Problema for o *maior* (`melhor_tipo == Problema`). Se houver empate ou se Descoberta tiver mais pistas, a regra não se aplica conforme descrito na spec ("frase que cita um erro E a causa/correção é Descoberta").
Correção: verificar `if prob > 0 && desc > 0 { TipoMemoria::Descoberta }` antes de eleger o melhor tipo.

5. `crates/zylos-evolucao/src/tipo_memoria.rs`, bloco CASOS: Violação de contagem mínima. A spec exige "pelo menos 12 de cada tipo". O array tem 10 ambíguos (contam como Descoberta), totalizando 26 Descobertas, mas apenas 8+8=16 Preferências, 16 Decisões, 16 Correções e 16 Problemas puros. Contudo, a spec exige 12 *por tipo*, e o teste deve garantir isso explicitamente. Além disso, faltam frases pt-BR com acentos reais nos testes, enfraquecendo a validação de `normalizar`.
Correção: ajustar o array para ter exatamente 100 itens garantindo ≥12 de cada tipo puro + 10 ambíguos, incluindo textos com acentos.

6. `crates/zylos-evolucao/src/tipo_memoria.rs`, linha 9: `as_str` retorna strings sem acento, mas a spec pede `serde(rename_all = "lowercase")` e `FromStr` aceitando sem acento. O `as_str` deve retornar o nome canônico (sem acento está ok), mas falta clareza se o output serializado bate com o esperado pelo resto do zylos-next. Não é bug, mas vale alinhar.