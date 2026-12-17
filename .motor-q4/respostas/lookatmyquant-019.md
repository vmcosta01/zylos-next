<!-- modelo: claude-fable-5.2 -->
## 1. O que este código faz

É a fase de **alocação** de um compilador de quantização, não de quantização em si:

- **Fim da medição** (loops `embed`/`kv`): para cada bucket de embeddings/head/ple e cada camada de KV, testa opções via `try_options(...)` gravando `dkl` por record em JSON, com `save()` incremental e log por tempo.
- `expert_buckets(E)`: agrupa experts MoE por tokens roteados em 1/8, 1/8, 1/4, 1/2 (ou bucket único).
- `load_sens` → `subtract_floor` → `fill_predictions` → `solve_knapsack_minimax`/`knapsack` → `program_of` → `write_plan`/`summarize` → `allocate`.
- O produto final é um **plano JSON**: um programa de quantização por camada/expert/bucket + larguras de KV. Nada de treinamento.
## 2. Algoritmos, calibração, formato, métrica, velocidade

- **Quantização**: "programas" próprios (`rq.PROGRAM`, `program_of` com sufixo `x` = termo cruzado), tipos `tr2/tr3/tr4` (trellis/Lloyd — `rq.EMBED_T = 256`, `ldlq_noise` com `row_rotation`), e tipos nomeados como llama.cpp.
- **Calibração**: mix templado/texto, WikiText-2 train; `rq.token_importance(freq, softmax_fisher, mode)`, `embedding_environment`, `head_inputs`, `ple_metrics` — erro ponderado por ativações.
- **Métrica**: KL (`kl()`), com `dkl_by_class` (por classe de tarefa) e `held_classes` (holdout) quando `b < 16`; `≥16` bits ⇒ `dkl = 0.0`.
- **Alocação**: `price(r, t)` = `mul × (bits + ops × OPS[fam] × weights) / batch` — custo por token decodificado, incluindo `ctx × bits/token` para KV. Orçamento por `--budget` absoluto, `--match` (referência × `--scale`) ou `--bits` por peso. DP knapsack discretizada em `cells=100_000` (numpy, `int8` para escolhas, custos arredondados para cima).
- **Minimax por classe**: até 12 iterações, `eta = 1.5/√(step+1)`, reajuste multiplicativo só das classes acima de `max_class_ratio`.
- **Velocidade real**: só `time.time()` e `out["seconds"]`. Não há tokens/s medido.

## 3. CPU vs GPU

Alocação, floors, previsões e DP são **CPU pura e baratos** (milissegundos a segundos). O caro está fora deste trecho: `Wt.data[ridx].cpu().double()` e `matrix(dtype=torch.float64)` — medição de embeddings em **float64**, e o `kl()` da parte 1, que exige forward passes.

## 4. Números concretos
`DEFAULT_RATIOS = {tr2: 4.04, tr4: 0.263, lm4: 0.48, lm5: 0.125, lm6: 0.032, lm8: 0.002}` (medianas KL÷KL@tr3 em SmolLM2/Qwen3.5); `FLOOR_NEAR = 2`; `cells = 100_000`; 12 iterações; seeds 7000/8000/9000; `recs[-...][:400]`.

## 5. O que o zylos copia / não copia

**Copiar:** (a) separar medição de alocação com records JSON; (b) `subtract_floor` — medir um baseline quase-exato e subtrair o piso isola o erro da quantização; (c) **previsão por âncora + tabela de razões** para medir poucas opções; (d) `price` com termo `ops` — é exatamente o que separa "fica na GPU" de "tem que voltar ao NVMe"; (e) buckets de experts por roteamento (crucial para 35B-A3B: experts frios a 2–3 bits, quentes a 6); (f) KV por camada; (g) minimax por classe.

**Não serve:** float64 (lento e 2× RAM); `DEFAULT_RATIOS` de SmolLM2/Qwen3.5 (não transferem para MoE); KL como métrica única — não capta perda de raciocínio; `int8` de escolha limita a 127 opções; `pick` é `(n_items, cells)` int8 ⇒ ~100 MB com milhares de itens; e **não há modelo de bandwidth nem de residência na VRAM de 6 GB** — falta mapear o plano em tiers (RAM 5200 vs NVMe vs VRAM) e limiter prefetch/expert paging para não travar o PC. Quanto a "melhorar" o modelo: isto aqui não há nada de fine-tuning/retificação — esse ganho viria depois, de um passo de treino.

— claude-fable-5.2 via GhostCLI · entrada 7854 / saída 3190 tokens
