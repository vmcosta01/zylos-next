# zylos-regua-cerebro

Prova do segundo cérebro (F89.1): escritório fictício, 120 perguntas com origem conhecida e as notas de busca e de resposta.

## O que tem dentro

- `base`: A base da prova: fatos, fontes e perguntas.
- `hoje`: Os lugares onde o zylos procura hoje, na forma que o medidor entende.
- `nota`: Notas da busca e da resposta, no total e por tipo de pergunta.
- `unica`: A busca única (F89.4) sobre a base da prova, com um lugar por tipo de fonte, e o `cerebro.buscar` que a entrega a um bot com as marcas da F89.5.

## Testar

```sh
cargo test -p zylos-regua-cerebro
```

## Documentos

- [Runbook: prova do segundo cérebro (F89.1)](../../runbooks/rb-segundo-cerebro.md)
- [Runbook: páginas do segundo cérebro (F89.2 a F89.15)](../../runbooks/rb-paginas-do-cerebro.md)
