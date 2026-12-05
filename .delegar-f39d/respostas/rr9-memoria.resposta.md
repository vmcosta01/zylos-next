VEREDITO: reprovado

1. **`crates/zylos-evolucao/src/memoria.rs`, linha 96 (`parse_linha`)**
   O tipo é extraído incorretamente de linhas antigas e novas. A função recebe `texto` (o conteúdo após `] `) e tenta validá-lo como tipo, o que sempre falha para o texto real da memória. Além disso, a variável `tipo` é calculada mas nunca retornada; a função retorna `(None, normal(texto))` ou algo similar dependendo do ajuste local, quebrando a extração de tipo caso seja usada no futuro.
   *Correção:* Extrair o tipo do bloco entre `[` e `]` antes do `split_once("] ")`.
   ```rust
   fn parse_linha(linha: &str) -> Option<(Option<TipoMemoria>, String)> {
       let sem_prefixo = linha.strip_prefix("- ")?;
       let (bloco_tipo, depois_do_tipo) = sem_prefixo.split_once("] ")?;
       let tipo_nome = bloco_tipo.trim_start_matches('[').split_whitespace().next().unwrap_or("");
       let tipo = tipo_valido(tipo_nome);
       let texto = depois_do_tipo
           .rsplit_once(" (")
           .map_or(depois_do_tipo, |(t, _)| t);
       Some((tipo, normal(texto)))
   }
   ```

2. **`crates/zylos-evolucao/src/memoria.rs`, linha 134 (`escolher`)**
   O parser de data falha silenciosamente se a linha não tiver espaço antes do parêntese da data (ex: `(2026-12-05)` colado no texto), resultando em string vazia e ordenação instável/incorreta entre itens do mesmo tipo. Embora os testes passem com o formato estrito gerado por `juntar`, linhas editadas manualmente podem quebrar a prioridade "mais nova primeiro".
   *Correção:* Fazer fallback buscando o último `(` caso `rsplit_once(" (")` falhe.
   ```rust
   let data = depois
       .rsplit_once(" (")
       .or_else(|| depois.rsplit_once('('))
       .map(|(_, d)| d.strip_suffix(')').unwrap_or(d))
       .unwrap_or("");
   ```