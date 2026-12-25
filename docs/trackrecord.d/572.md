### 2026-12-25 — F39.45: primeira rodada real da medição de sessão no noturno

Noite 51710972822 (25/12), job "Ao vivo (ghostcli claude-sonnet-5-5)", com o noturno já em série (#526). O exemplo 23 rodou 4 tarefas sintéticas (preços, notas, config, log) nos dois braços, 2 vezes cada, e o resumo trouxe "ok medição de sessão (F39.45): tokens e custo reais em medicao/sessao.md".

| braço | acerto | tokens de entrada (média) | voltas (média) | custo US$ (soma, 8 execuções) |
|---|---|---|---|---|
| zylos completo | 8/8 | 14454 | 5,8 | 2,00 |
| harness mínimo | 5/8 | 4358 | 2,8 | 0,77 |

- O mínimo gasta cerca de um terço dos tokens, mas errou 3 de 8: "preços" nas 2 repetições (parou na 1ª volta, ~900 tokens) e "config" na 2ª. O completo acertou tudo.
- Rastro: 68 pedidos gravados e refeitos byte a byte, 0 linhas ruins.
- Custo pelo preço pessimista do noturno (15/75 USD por milhão), não a fatura.

- ✅ F39.45: números reais de tokens e custo em sessão completa, medidos na rodada noturna. Na tabela, a linha "F39.45 + F39.46" vira ✅ (a 39.46 já tinha o portão testado).
