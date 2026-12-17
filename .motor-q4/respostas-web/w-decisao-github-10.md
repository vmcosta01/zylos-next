<!-- modelo: claude-sonnet-5-5 -->
## 1) Técnicas e números medidos no material

- **sprayberry-archive/hybrid (askalf/hybrid)** — roteador local-first cujos níveis mais fortes **não são modelos**. Medido em `bench_router.py`, 22 queries rotuladas, qwen2.5:7b em caixa de 8 núcleos **sem GPU**, v1.5.0: `ON-BOX 17/22 (77%)` sem chamada externa; `ON-BOX SAFETY 17/17 corretas (zero respostas erradas servidas)`; `TEMPLATE 7/7` problemas com forma reconhecida, exatos, **0 ms e 0 chamadas de modelo**; `CATCHES 2/2` erros confiantes de aritmética interceptados e escalados. Caso exemplar: local respondeu 981.7 (errado, capturado pelo verificador), `claude-haiku-4-5` deu 972.17 **errado 5/5 vezes determinístico**, o template deu 971.7 exato. Escopo declarado: uma classe de query, 1 query × 5 amostras, medido 2026-08-10.- **KJLavender/office-judge** — cadeia regras → modelo decisão 4B (Kev-4B) → LLM → humano. Em 100 mensagens held-out: **0 de 56 vazamentos perdidos, acurácia 0.93, 42% das frases exigiram o LLM**; limiar congelado migrou para conjunto novo com **0.88 (0.89 re-ajustado)**; **Kev-4B p50 62 ms/frase numa RTX 3060 Ti**; Kev-4B **AUC 0.98** mas o cutoff 0.5 padrão perdeu 42% dos vazamentos; encoders pequenos (Julia-1, Laya) **AUC 0.66–0.80** e inutilizáveis em chinês tradicional.
- **dennisonbertram/llm-model-routing-benchmark**

⚠️ resposta CORTADA no teto de max_tokens; aumente max_tokens se precisar do resto.

— claude-sonnet-5-5 via GhostCLI · entrada 13552 / saída 3500 tokens
