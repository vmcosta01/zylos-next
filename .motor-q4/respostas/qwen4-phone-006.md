<!-- modelo: claude-opus-5-5 -->
## 1. O que o repositório faz de verdade
É um **log de decisões + harness de julgamento**, não o motor. A produção aparece de passagem: `engine/nord/model.c` (decode NVQ3), `quant/nvq3_pack.py` (encoder), `nvq3_fmt.py`/`nvq3_merge.py`/`nvq3_apply.py` (layout/empacotamento). Os scripts são avaliadores: `hstudy.py --mix` (erro de saída do bloco MoE sob roteamento real), `mixc_sens.py`/`mixc_probe.py`/`mixc_plan.py` (sensibilidade, sonda KL, knapsack), `mix_build.py --plan --gptq-cap --blobs` (imprime orçamento do hot set), `train_k4.py --exclude` (KD), `ho60_clean.py`, `bench/loops.py`.## 2. Quantização, calibração, formato, métrica
- **NVQ2**: codebooks VQ 2‑D aprendidos, escala por grupo 64 (4‑bit, 16 codebooks), ajuste ponderado por ativação. Bits/weight com scales+ids: d2k4 2.125, d2k5 2.625, d2k6 3.125, d4k7 1.875, d4k6 1.625.
- **NVQ3**: `{format, stride, offset, size}` por expert → **um tensor com bit-width misto**. Bom para você.
- **Calibração**: 790 gerações greedy em Q8 dos **próprios traces** (GSM8K removido) + logits Q8 + entradas MoE capturadas; Hessian GPTQ de calibração+trace.
- **Alocação**: knapsack múltipla exata sobre 160 células quentes ao byte do hot set; peso por camada de sonda KL (1ª/última 10–20× mais sensíveis).
- **Métrica**: KLD + same‑top‑token vs Q8_0 k8 em ho60 (76 chunks), PPL, benchmarks, loops.
- **Velocidade: nenhuma.** Zero tok/s, zero IO/page‑fault — exatamente o que o zylos precisa medir.

## 3. CPU vs GPU
O texto não distingue ("phone build"). Deduz‑se: VQ/GPTQ/KD são offline; decode é runtime. Para o i5‑13420H+RTX 3050 6 GB: hot set **não** cabe em VRAM junto com KV cache; hot set na DDR5, cold em NVMe.
## 4. Números
ho60 limpo: 90.97% / KLD 0.208 (17/76 chunks vazavam 48–511 tokens). k4→k8: 85.9%/0.266 → 89.3%/0.156. Hadamard: +3–5% erro (0.1317→0.1352). 192/256 experts: ho60 melhora (87.95%/0.269, 8.64→6.48 GB) mas GSM8K 80.6→79.4, HumanEval 76.8→73.2, loops 87→142. Mix: −40% erro a bits iguais. mixC: plano previa 0.67× erro, medido **1.18× pior**. KD 200 steps: cal KL 0.262→0.186, ho60 −8%, drift 0.048. GPTQ só‑calibração: até 11% pior; com trace ±2%. Hot set 6.476 GB.

## 5. Copiar / não copiar
**Copiar**: (a) protocolo de split limpo com `--exclude` de overlap ≥48 tokens — contaminação inflou +0.5pp; (b) `nvq3_fmt` por‑expert (tiering + mmap seletivo, casa com SSD/RAM/GPU); (c) calibrar com traces do próprio modelo; (d) `loops.py` e benchmarks de geração: **KL de holdout sozinha enganou** (pruning melhorou holdout e piorou geração); (e) dimensionar pelo hot set, não pela média de bits.
**Não copiar**: alocação sensível‑por‑célula (não prediz KL global — validar sempre com ho60 curto por candidato); Hadamard; k dinâmico por token; KD curto como ganho (troca top‑1 por spread).
**Falta e você tem que escrever**: modelo de paging SSD→RAM→VRAM, prefetch do hot set e latência por tok/s. Nada disso existe aqui.

— claude-opus-5-5 via GhostCLI · entrada 3722 / saída 3431 tokens
