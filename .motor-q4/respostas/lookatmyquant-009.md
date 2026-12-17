<!-- modelo: claude-fable-5.2 -->
# `accuracy_quant.py` — análise

## 1) O que o código faz de verdadeÉ um **alocador de bits + política de calibração**, não um quantizador. `allocate_accuracy_first()` recebe `tensor_specs` (stats vindos de fora), `budget_bytes` e `format_costs` (bytes reais empacotados) e devolve `{"peso": {"fmt": "rtr3"}}`. O pipeline: `greedy_fill` → `exchange_repair` → `frontier_repair` (DP bounded com `_frontier_groups`/`_prune_frontier`) → verificação final com rollback para `baseline`. `_format_menu()` monta o "cardápio" por matriz (bytes crescentes, loss decrescente) usando `accuracy_first_sensitivity()` e curvas empíricas (`empirical_residual_curve` + `curve_correction`). `AccuracyFirstPolicy` expõe hooks (`configure`, `quantize_matrix_params`, `weight_calibration_tokens`) que **retornam dicts** — quem implementa a quantização é outro arquivo. O arquivo termina cortado em `alloca…`.
## 2) Algoritmos, calibração, formato, métricas, velocidade
- **Quantização:** nenhuma. Não há K-means, GPTQ/AWQ, Hessiano (`transform_hessian = polish_loss = None`) nem Viterbi real — só `cd_iters: 1`, `viterbi_look: 32` passados adiante.
- **Calibração = ponderação de tokens:** `token_features_from_logits` (entropia, top1, margin 1º/2º, posição, flags `is_think/is_post_think/is_digit_or_code/is_response`) → `focused_contest_token_weights`.- **Alocação:** quase-knapsack. Loss previsto = `importance · exp((rate−2)·log_ratio + correção)`, onde `log_ratio = log(probe_kl_3b/probe_kl_2b)` ∈ [0.12, 0.65].
- **Formato de arquivo:** não definido; só custo em bytes inteiros + taxa nominal (`rtr*`, `lm*`, `fp16`).
- **Métricas:** proxies (`probe_kl_2b/3b`, `probe_fork_flip_2b`, `probe_margin_erosion_2b`, `probe_close_drift_2b`, `fisher_energy`). **Não há holdout, nem KL real medido aqui.**
- **Velocidade:** nada medido; Python puro.## 3) CPU vs GPU
Só os dois primeiros (torch, `@torch.no_grad`, vocab fatiado em blocos de 128) podem ir para GPU. O resto (heapq/bisect/itertools) é CPU e leve. **Nenhuma inferência, nenhum dado de calibração coletado.**
## 4) Números concretos
Clamp de peso [0.1, 12.0]; `difficulty = 1 + 0.45/(0.3+margin) + 0.12·entropy`; +0.4 think, +0.85 boundary, +0.14 post-think. Mult. de sensibilidade: camada média ×1.35, `attn_k/v/o` ×1.5, `ssm_out` ×1.10, ×(1+0.18·depth⁴). Resíduo clampado ±1.1; `confidence = (int/3)/(1+0.55·reversals)/(1+0.18·rough/int)`. Trocas: 5 iterações, ganho > 2.5% do bruto. Frontier: largura `min(12, max(4, √n+2))`, DP cap `min(384, max(112, 8192/n))`, overhead 1.25%. Config: `calib_batch_limit 64`, `cross_alpha 0.5`, `polish_time_frac 0.25`.

## 5) O que o zylos copia / não serve
**Copiar:** (a) **contabilidade exata de bytes empacotados** (scales+headers+padding) — essencial com 6 GB de VRAM; (b) o padrão *greedy → troca → DP bounded → rollback se pior*; (c) ponderar tokens de calibração por fronteira/código/dígito; (d) os sondas `fork_flip`/`margin_erosion` para modelo raciocinante.

**Não serve:** as constantes mágicas (1.35, 1.5, 0.45/0.3) são tunables de outra família de modelos (`ssm_out` ⇒ híbrido Mamba); a curva ancorada em 2 bits sem dados; a ausência de holdout real; e, sobretudo, **nada de banda/levelamento SSD↔RAM↔VRAM** — que é exatamente o gargalo do seu alvo (≈29 GB de pesos a 4 bits não cabem em 23.7 GB + 6 GB). Esse módulo é só a ponta "decisão"; o motor de streaming você escreve do zero.

— claude-fable-5.2 via GhostCLI · entrada 7184 / saída 2280 tokens
