<!-- modelo: claude-opus-5-5 -->
## 1. O que este código faz de verdade

- **Pipeline em 3 etapas**: `compiler.py measure` (comprime uma peça por vez, resto exato, grava KL vs. o modelo original) → `compiler.py allocate` (knapsack: escolhe um código por peça com menor soma de KL dentro do orçamento) → `quantize.py --plan` (rebild + ppl/KL).
- **`accuracy_quant.py`**: `focused_contest_token_weights` (peso por token do Hessian) + `allocate_accuracy_first`/`AccuracyFirstPolicy`, com solver em 3 estágios (greedy fill → pairwise exchange → DP de fronteira limitada) que fecha no **orçamento de bytes físico exato** (headers, scales FP16, padding).
- **`row_importance.py` / `rowgroup_alloc.py` / `row_allocation.py`**: Fisher por linha → plano de 1–4 bits por grupo de linhas → formato `opgraph-packed-1`.
- **`finetune.py`**: destilação proximal com realocação de bits no meio do treino. **`gguf_compiler.py`**: emite GG

⚠️ resposta CORTADA no teto de max_tokens; aumente max_tokens se precisar do resto.

— claude-opus-5-5 via GhostCLI · entrada 7534 / saída 3000 tokens
