# Dataset do otimizador de prompt (F25.1e)

`formato-50.jsonl`: 50 casos em 5 grupos de 10 (conta só com o número, data em ISO 8601,
sentimento com um rótulo, capital, extração em JSON). Todos com critério exato ou esquema
JSON: a resposta certa com texto em volta tira zero. Com a `ALMA.md` genérica do benchmark
("Você é um assistente prestativo."), os modelos costumam explicar a conta, pôr a data por
extenso ou o JSON dentro de um bloco de código, e perdem pontos que uma instrução de formato
recupera. É o que o aceite do plano mede: o otimizador precisa ganhar 10 pontos ou mais na
validação (20 casos que ele não viu enquanto escolhia).

Rodar contra um modelo de verdade (no runner noturno, com a GhostCLI):

```bash
cargo run -p zylos-e2e --example bench_otimizador -- ghostcli <modelo> evals/otimizador/formato-50.jsonl
```

Importar no gateway: `zylos eval importar evals/otimizador/formato-50.jsonl --nome formato-50`.
