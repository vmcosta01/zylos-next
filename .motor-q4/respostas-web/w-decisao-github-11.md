<!-- modelo: claude-opus-5-5 -->
## 1) Técnicas concretas e números medidos

**Kahaan-307/llm-routing-bench** (único com medidas em GPU de 8 GB, Qwen3 8B e Llama 3.1 8B em 4-bit via Ollama + gpt-oss-120b como modelo forte; 300 prompts: 120 GSM8K/120 MMLU/60 HumanEval):
- Cascata por **acordo de respostas**: modelo local responde + mais 3 amostras; escala só se discordarem. `guard+agree` (alvo 97%): Qwen3 8B Run A **97,7% retido (LB 95,1), 66,6% de tokens fortes evitados, 21% escalados**; Run B 97,9% (LB 96,0), 71,0% evitados; Llama 97,0% (LB 94,9), 51,7% evitados, 48% escalados.
- **Guard de truncamento**: Qwen3 8B bateu o teto de 2.048 tokens em ~1 de 6 prompts, quase todos HumanEval, mesmo com `/no_think`; escalar esses primeiros foi o melhor ajuste encontrado para Qwen (e irrelevante para Llama).

**seanpoyner/llm-cost-routing** — Paper C (τ-bench airline, sandbox N=50): roteamento preditivo de dificuldade ficou **em ou abaixo do aleatório** em tarefas agênticas; cascata *escalate-on-failure* com oráculo **0,727–0,753 vs 0,628** do "sempre-forte"; melhor recall de juiz **~0,60** (falhas silenciosas limitam a cascata). Paper B (25 modelos, 290 prompts): 0/28 diferenças pairwise significativas no topo (TOST+BH-FDR); baratos atingem **95–96%** do melhor âncora; roteador com head de embedding recupera **APGR 0,004** em pool de paridade.
**tzockoll-creator/llm-tco-router**: heurísticas grátis (<1 ms), classificador leve **só para o ambíguo**, validação **determinística** (Pydantic/JSON estrito, `numeric_tolerance ±0,01`, `null` vs `"N/A"`), TCO somando *todas* as chamadas, e `expected_schema` só com tipos/nullabilidade (sem vazamento de gabarito); 30 prompts 10/10/10.

**llm-cascade-router** (1º item, README truncado): cache semântico SQLite + analisador de complexidade (Qwen2.5-Coder-7B via Ollama) + `COMPLEXITY_THRESHOLD=65` + dashboard. **Nenhum número medido.**

**sugeerth/llm-router**: barra `need = 0,68 + 0,27 × complexidade`, "o mais rápido que atinge a barra",

⚠️ resposta CORTADA no teto de max_tokens; aumente max_tokens se precisar do resto.

— claude-opus-5-5 via GhostCLI · entrada 9266 / saída 3500 tokens
