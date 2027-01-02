# zylos-ensaio

Ensaio do bot com ferramentas de mentira (F115). O bot recebe um pedido e ferramentas com o nome das de verdade, que só mexem em arquivos, e-mail, agenda e formulários em memória. A nota sai do que mudou ali, inclusive do que ninguém pediu para mudar, e não do que o bot disse.

| Módulo | O que faz |
|---|---|
| `tipos` | O mundo, o caso e a conferência, em JSON. |
| `palco` | As ferramentas de mentira, em lista fechada: o que não está nela é recusado e anotado. |
| `nota` | Compara o mundo de antes com o de depois. |
| `prova` | `provar`: o caso só vale se aprova a solução certa e reprova quem não faz nada, troca um valor ou mexe no que ninguém pediu. |
| `pessoa` | Um segundo modelo no papel do cliente, só com os fatos dele. Se falhar ou disser a resposta certa, o caso fica sem nota. |
| `rodar` | Roda o caso com um modelo, até um limite de passos e de tokens. |

Quem usa: a melhoria noturna (`zylos-evolucao`), nos casos com `ensaio`. Para conferir os casos sem gastar com modelo: `zylos-cli evolucao provar`.

Ideias do [agent-learning-kit](https://github.com/future-agi/agent-learning-kit), da Future AGI (Apache-2.0), reescritas em Rust.

## Testar

```sh
cargo test -p zylos-ensaio
```

## Documentos

- [Runbook: Autoaprendizado e Evolução do zylos](../../runbooks/rb-zylos-evolucao.md)
- [zylos-evolucao](../zylos-evolucao/README.md)
