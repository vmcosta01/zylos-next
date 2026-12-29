### 2026-12-29 — 68.9 e 78.12: duas lições do kev-gpt medidas

- 🟡 68.9: comprimir a memória da conversa em 8 bits, medido no nosso Qwen4 (Q2_K_XL, na nuvem), não piorou além do ruído em autos inventados nem em texto comum. Deixar as chaves em 16 bits não ajudou e foi descartado. `zylos-bancada autos` (`crates/zylos-bancada/src/autos.rs`) inventa os autos e as perguntas de resposta única. Números em `docs/motor-local/licoes-kev-gpt.md`. aceite: respostas certas em conversas maiores que 4.096 tokens.
- 🟡 78.12: o rascunho por repetição não acelera conversa (de -3% a +1%) e acelera resumos em uns 11% a 17%, pelo custo de conferir medido no nosso Qwen4 na nuvem e 168 respostas gravadas. Números em `docs/motor-local/licoes-kev-gpt.md`. aceite: medir no PC o custo de conferir cada token.
