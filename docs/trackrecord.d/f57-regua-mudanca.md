### 2026-12-26 — F57.7: medição maior, só com fatos que mudam depois

- 🟡 57.7 (medição de mudança): `crates/zylos-avaliacao/src/compactacao_mudanca.rs` (novo),
  `examples/21_compactacao_dura.rs` com `ZYLOS_COMPACTACAO_PLANO=mudanca` e o plano
  `docs/benchmarks/compactacao-dura/PLANO-MUDANCA.md`, gravado antes de rodar. Falta a rodada com
  modelo real no PC, uma por mudança (56.4, 44.5 e 44.6).
  - Tamanho fixo: 80 tarefas novas, 960 perguntas por ponta. Decide por limites de 95% sobre a
    diferença por tarefa, com margem de 3 pontos: piora, não piora ou inconclusivo.
  - Continua de onde parou, recusa saída de outra medição e para sozinha, com tudo salvo, quando
    o provedor falha em 3 execuções seguidas. Falha do provedor não conta como erro do modelo.
  - Os dados da régua geral não mudaram (teste com o hash dos textos das 12 tarefas).
  - Nenhuma chave mudou de fábrica.
