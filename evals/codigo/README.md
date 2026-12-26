# Busca no código do zylos (F39.47 e F39.74)

- `perguntas.jsonl`: 20 perguntas em português sobre o zylos e o arquivo que responde a cada uma.
  Ficam de fora do ajuste dos pesos.
- `ajuste.jsonl`: 109 perguntas usadas só para escolher os pesos (`ajustar_pesos`).
- `simbolos.jsonl`: 20 símbolos sorteados do repositório e onde cada um é definido.

```
cargo test --release -p zylos-grafo-codigo --test busca_codigo
```

O teste falha se a busca perder para a comparação, que é contar as palavras da pergunta em cada
arquivo (para os símbolos, o primeiro lugar em que o nome aparece no texto, como faria o `rg`).

| Medida (25/12/2026) | Busca do zylos | Só texto |
|---|---|---|
| Arquivo certo entre os 5 primeiros | 50% | 20% |
| Posição média (MRR@10) | 0,42 | 0,09 |
| Definição do símbolo em primeiro lugar | 19 de 20 | 13 de 20 |
