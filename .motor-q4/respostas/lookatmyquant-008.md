<!-- modelo: claude-opus-5-5 -->
## 1) O que este código faz de verdade
Loop `for i in range(n_layers)`: agrupa módulos em `stages_of[i]`, quantiza via `stage_by_matrix` (densos) e `quantize_experts` (MoE), com opções de busca de "gauge" (α), refino GSQ e fine-tune. Há **dois fluxos paralelos**: o modelo quantizado (`hq`, `kwq`) e o modelo de referência (`hr`, `kwr`, `keep_ref`), propagados por `run_layer`. `quantize_experts` roteia os tokens de calibração (`routed`) para cada expert, monta H por expert e quantiza `gate_up`/`down`. No fim: soma de bits, `evaluate_all`, `benchmarks`, `EXPORT.write`, `torch.save`.## 2) Algoritmos, bits, formato, qualidade
- Quantização: programas/lattice por linha — `word(p, target, H, seed, trellis_for(rows), in_seed=…)`, `N.lloyd_max`/`lamq_codes`, refino `gsq_refine`.
- Calibração: `H = X.T@X/len(X)`, `A.damped_hessian`; a `down` usa `A.dense_down_moments` com a intermediária **já quantizada**; termo cruzado `W @ cross_target(H, D)`, `D = refᵀx/n − xᵀx/n` (orientado a KL contra a referência).
- Alocação de bits: `plan["experts"]` dá **buckets de experts que compartilham programa** (bits diferentes por bucket) e `plan["kv"]` → `A.KVCache.bits_per_value()`; lineares pequenos em `keep` ficam a 16 bits.
- Taxa **medida**: `net.rate_bits()`, escalas `RowColScale` contam 16 bits — bits/weight real, não nominal.
- Formato: `EXPORT.write` (matrizes + tabelas + meta), `--save-codes` (códigos + avaliação + plan), `--save` só deltas, `library/layer{i}.pt` por camada (com `library.clear()` para liberar RAM), `reference.safetensors` com ids+logits fp16.
- Qualidade: KL/PPL em `test` (holdout), `mix kl` por fonte, `calibration kl`, held-out loss de fine-tune e GSQ **com revert se piorar**. Velocidade: `seconds per layer`, `quantize seconds`, `eval seconds`.
## 3) CPU vs GPU
GPU (ou MPS): forward de calibração/avaliação/export (`run_layer`, `model(ids).logits`); `empty_cache` só existe para cuda/mps. CPU: todo o núcleo de quantização — `W.detach().cpu().double()`, `H_all…cpu().double()`, `damped_hessian`, `net.matrix(dtype=float64)`. Fine-tune com `requires_grad` exige GPU.

## 4) Números concretos
1×128 tokens no `reference.safetensors`; mínimo `len(inp) >= 8` para H (senão `torch.eye`/`H_all`); 16 bits para keep/escalas; 4 janelas em `evaluate(model, ref, calib, 4)`; seeds `1000*i+500+2e+…`; saídas `.3f` bits/weight e `bits/8e9` GB; `% de códigos movidos` no GSQ.

## 5) Para o zylos
**Copiar:** contagem de bits real (`rate_bits`); calibração por-expert com tokens roteados (essencial num A3B); Hessian amortecido + termo cruzado com a referência fp (é o ganho real a 4 bits); KV quantizado à parte; protocolo "mede held-out → aplica ou reverte"; export de códigos/tabelas + logits de referência para validar o runtime SSD/RAM/GPU; salvar por camada (RAM limitada).
**Não servir:** float64 na CPU com `state_dict` clonado por α (gauge search) — multiplica RAM/tempo e trava o notebook; fine-tune `RowColScale` (backprop de horas); manter o modelo de referência inteiro residente (35B×2); `benchmarks` no PC de destino como critério de decisão.

— claude-opus-5-5 via GhostCLI · entrada 4360 / saída 3903 tokens
