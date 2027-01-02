# zylos-pje-simulado

PJe de mentira para testes (F86.7): imita as telas de juntar petição, falha de propósito e registra tudo o que recebeu.

PJe de mentira, só para testes (F86.7). Sobe em 127.0.0.1, imita as telas de juntar petição, falha de propósito conforme o cenário e registra tudo o que recebeu, para o teste provar o que o zylos fez e o que não fez. Nunca fala com um tribunal.

## O que tem dentro

- `cenario`: Cenários do simulado: cada um muda uma coisa do comportamento do PJe.
- `estado`: Estado do simulado: a lógica pura, sem rede.

## Testar

```sh
cargo test -p zylos-pje-simulado
```

## Documentos

- [RB-zylos-juridico: rotinas jurídicas (F64, F66, F82 e F86)](../../runbooks/rb-zylos-juridico.md)
