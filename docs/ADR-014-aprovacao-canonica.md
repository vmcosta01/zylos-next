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

## Situação (F15, 2026-12-01)

- `zylos-hitl` foi removido do workspace; o hash de equivalência, os níveis e o resultado tri-estado estão em `zylos_approval::politica`.
- `zylos-live-comm::approval` virou só os eventos `aprovacao_criada` e `aprovacao_decidida`, construídos a partir do tipo canônico.
- `zylos-task-durability/approval_hash.rs` foi removido; o hash é `zylos_approval::politica::hash_equivalencia`.
- Rotas únicas `/api/v1/aprovacoes`; as antigas mandam `Deprecation`.
- Regras lembradas (15.5): escopo de um bot ou de todos (`*`), alvo, validade e revogação com histórico (`GET /aprovacoes/regras`, `POST /aprovacoes/regras/:id/revogar`).
- Prazo (15.6): `[aprovacao] prazo_minutos` e `ao_expirar` no bot; a vigia do gateway manda `ApprovalReminder` na metade e expira com "negado por tempo" no fim.
- Sentinela (15.4): remediações que esperam aprovação entram na caixa como pedidos do bot `sentinel`; as rotas `/sentinel/remediations/:id/approve|reject` são aliases depreciados.
- Lote (15.7): `GET /aprovacoes/grupos` agrupa os pendentes pelo hash de equivalência, e `POST /aprovacoes/grupos/:hash/decidir` decide todos de uma vez. Na caixa das execuções, o hash usa só bot, ferramentas e argumentos, então a mesma chamada em execuções diferentes é "igual".
- `crates/zylos-approval/tests/arquitetura.rs` falha se aparecer um segundo `struct ApprovalRequest`.
- A remoção dos duplicados acontece num PR próprio, depois que o agente estiver usando `zylos-approval`.
