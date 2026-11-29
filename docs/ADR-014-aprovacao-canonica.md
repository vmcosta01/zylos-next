# ADR-014: `zylos-approval` é a implementação canônica de aprovação humana

Data: 29/11/2026. Estado: aceita.

## Contexto

Existem quatro implementações sobrepostas de aprovação humana:

- `crates/zylos-approval`: armazenamento SQLite, usado pelo gateway.
- `crates/zylos-hitl`: não é usado por nenhum outro crate.
- `crates/zylos-task-durability/src/approval_hash.rs`: hash de equivalência de pedidos, sem consumidor.
- `crates/zylos-live-comm` (`approval.rs`, `equivalence_approval.rs`): cópia local.

O motor do agente (fase F1 de `docs/PLANO.md`) precisa pausar e retomar execuções à espera de uma decisão humana, e precisa de uma única fonte de verdade.

## Decisão

`zylos-approval` é a implementação canônica. O agente e o gateway falam só com ela. Na fase F2.2 o hash de equivalência (aprovar uma vez, valer para pedidos equivalentes) é portado para `zylos-approval`, e `zylos-hitl` e as cópias em `zylos-live-comm` passam a reexportar ou são removidos.

## Consequências

- Nenhum código novo usa `zylos-hitl` ou `zylos-live-comm::approval`.
- A remoção dos duplicados acontece num PR próprio, depois que o agente estiver usando `zylos-approval`.
