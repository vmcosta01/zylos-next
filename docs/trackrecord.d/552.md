### 2026-12-25 — Auditoria de fim de fase da F13, F14, F15, F16, F18, F28 e F36

- As sete fases fechadas sem auditoria ganharam `evals/audits/fNN-audit.md`: auditoria isolada pelo Fable 5.2 (GhostCLI), cada achado conferido depois no código. Nenhum achado alto.
- Refutadas em parte: 13.2, 13.7, 14.4, 14.5, 14.6, 15.1, 15.2, 16.8, 28.2, 36.1, 36.3, 36.7 e 36.8. Os achados médios viram conserto.
- 🟡 **38.7, 38.8, 39.37 e 46.8**: código e testes existem, mas nada no programa os chama. Voltam a 🟡 até a ligação.
- `docs/deriva/trackrecord-base.txt` perde as linhas da F13, F14, F15, F16, F18 e F28. A F36 continua, porque falta o `HANDOFF_F36.md`.
