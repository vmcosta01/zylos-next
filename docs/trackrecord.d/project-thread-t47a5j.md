### 2026-12-30 — 82.1: a conta do réu preso mostra o próprio começo (defeito 329)

- No PC, com texto inventado, `juridico.prazo` mostrou "Início do prazo: 21/01/2027" e vencimento em 07/01/2027: o vencimento era o da conta que corre no recesso (CPP, art. 798-A), e o início, o da que para. As datas de vencimento estavam certas e não mudaram.
  - Cada conta que começa em outro dia diz o dela, com a publicação: "Começo desta conta: 21/12/2026, com a publicação em 18/12/2026" (`crates/zylos-juridico/src/prazo_teor.rs`, `crates/zylos-juridico/src/djen.rs`).
  - Teste: `conta_do_reu_preso_mostra_o_proprio_comeco` (`crates/zylos-juridico/tests/intimacoes.rs`).
