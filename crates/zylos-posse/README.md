# zylos-posse

Posse do que o zylos cria no disco: marca de dono antes de apagar (F39.31) e trocas que voltam atrás (F39.51).

## O que tem dentro

- `dono`: De quem é uma pasta: só quem a marcou pode apagá-la (F39.31).
- `troca`: Trocar uma pasta por outra sem perder a de antes se algo falhar no meio (F39.51).

## Testar

```sh
cargo test -p zylos-posse
```

## Documentos

- [Runbook: o zylos não perde trabalho (`crates/zylos-posse`, F39.15, F39.20, F39.31, F39.38, F39.42, F39.43, F39.51, F39.105 e 34.17)](../../runbooks/rb-zylos-nao-perder-trabalho.md)
