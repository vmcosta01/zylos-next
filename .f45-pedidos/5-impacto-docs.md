# F45.10 — impacto de mudança em documentos e processos (`consumes`/`produces`) e consumidores de fora

Onde: `crates/zylos-grafo-codigo/src/impacto_docs.rs` (novo; veja `impacto.rs` para o estilo) + ação `zylos-cli documentos impacto <ALVO> [--pasta P]`.

- Cada `.md` pode ter no frontmatter `consumes: [a.md, ../x/b.md]` e `produces: [output/r.md]` (listas YAML em linha ou em bloco `- item`). `CONTEXT.md` também conta: `## Entradas` = consumes, `## Saídas` = produces.
- Arquivo `.zylos/consumidores.toml` na raiz: `[[consumidor]] nome = "Planilha do financeiro" le = ["relatorios/*.md"] contato = "..."` (consumidores fora do projeto).
- `pub fn impacto(raiz, alvo) -> Impacto { diretos: Vec<String>, indiretos: Vec<String>, de_fora: Vec<String> }`: quem consome o alvo (direto), quem consome o que esses produzem (indireto, até 5 níveis, sem repetir, sem laço infinito), e consumidores de fora cujo glob casa com o alvo ou com algo produzido por quem o consome. Também conta link markdown para o alvo como consumo direto.
- CLI imprime "Se você mexer em X:" e as três listas; `--format json` também.
- Testes: cadeia a→b→c (indireto), consumidor de fora por glob, laço a↔b não trava, link markdown conta.
