### 2026-12-09 — F39 grupo A (restantes): F39.22 bateria adversarial do CCR e F39.41 retenção por ferramenta

- ✅ F39.22 — `crates/zylos-agente/tests/ccr_adversarial.rs`: 9 casos em 6 categorias, todos passando; relatório `ccr-adversarial.json` em `ZYLOS_NOTURNO_EXECUCOES`.
- ✅ F39.41 — `crates/zylos-agente/src/retencao.rs` ligado ao laço (`corte_de`); testes no laço: 1 MB com `integral` para no teto duro de 200 mil, `integral` passa do máximo geral, `cortar` usa o limite da regra.
- Rascunhos: GLM-5.3 (o GPTAstra estava instável); o da bateria não compilava e foi reescrito pela intenção.
- Revisão: Opus 5.5 (T16) e Fable 5.2 (T15, porque o Opus estourou o tempo), cada uma numa conversa nova na GhostCLI. Foram aplicados: o aviso quando `ZYLOS_RETENCAO` é inválida, o mesmo `Instant` em todas as threads, a checagem de chaves distintas e do tamanho do depósito, e a criação da pasta do relatório.
- Rejeitado: exigir que a visão mostre `error_count=0` (é um falso positivo, que a especificação aceita mas não exige).
- Simplificador (Sonnet 5.5, porque o GPTAstra caiu): aplicado o `map_err` no limite; a reescrita de `do_ambiente` com `filter` foi recusada porque ficou menos legível.
