# zylos-cerebro

F89.2: páginas do segundo cérebro em Markdown, com ligações, versões e separação por cliente.

Páginas do segundo cérebro (F89.2): arquivos Markdown que abrem no Obsidian, com ligações nos dois sentidos, versões e separação por cliente.

## O que tem dentro

- `busca`: Uma busca só (F89.4): cada lugar que guarda memória responde com os seus melhores trechos, e aqui eles viram uma lista.
- `cabecalho`: O cabeçalho YAML de cada arquivo, na forma que o Obsidian lê.
- `cofre`: A pasta do cérebro: criar, ler, gravar, renomear e achar páginas.
- `corpo`: O corpo das páginas que o zylos escreve: resumo, fatos com origem e anotações.
- `escritor`: F89.7: páginas que se escrevem.
- `esquecer`: F89.11: esquecer um nome de verdade.
- `ligacoes`: Ligações `[[nome#seção|rótulo]]`, na forma do Obsidian.
- `mapa_conversa`: Mapa de uma conversa longa, sem modelo (F89.8b): poucos trechos, os mais diferentes entre si, sempre com o pedido inicial e a última resposta.
- `paginas`: As páginas e notas do caderno como um `Lugar` da busca única (F89.4).
- `quando`: F89.14: quando a coisa aconteceu e até quando vale, sem modelo.

## Testar

```sh
cargo test -p zylos-cerebro
```

## Documentos

- [Runbook: páginas do segundo cérebro (F89.2 a F89.15)](../../runbooks/rb-paginas-do-cerebro.md)
