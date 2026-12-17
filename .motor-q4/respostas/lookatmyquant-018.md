<!-- modelo: claude-opus-5-5 -->
## 1) O que este código faz de verdade
Orquestra `quantize.py` em 4 fases: `measure` (sensibilidade), `allocate` (DP), `uniform`/`shuffle` (ablação), `run` (quantização sequencial com cross-terms). Em `measure()`: carrega o modelo em `rq.DEV`, congela, monta calib/held‑out, pré‑computa `ref_lp`, e por item faz `set_w(rq.word(op,W,H,seed,trellis).matrix())` → `kl()-floor` → restaura `orig`. `capture()` usa forward pre‑hooks em grupos de 4 camadas + exceção `rq.Stop` para liberar memória; `ldlq_noise()` injeta erro sintético com forma de QuIP/LDLQ; `rate_bits()` dá o custo em bits por fórmula; `FixedRouting` congela o roteamento MoE. **Não** contém quantizador, codebook nem container de arquivo — só JSON (`ccSensL0.json`, `plans/x.json`).

## 2) Algoritmos, métrica, formato
- **Métrica:** KL_forward = E_p[log p − log q] em janelas *held-out do split de treino* (nunca test), floor subtraído; `--digit-weight` pondera posições de dígito; `dkl_by_class` por fonte.
- **Calibração:** H = XᵀX/n amortecido (`damped_hessian`), damping 0.01 tipo GPTQ; por expert, só tokens roteados, fallback `eye` se <8 tokens.
- **Alocação:** knapsack de escolha múltipla; preço = bits armazenados + cache/token + ops de decode; assume aditividade ("o run diz quão longe isso vale").
- **Trélis:** `TrellisCode(12,k,T)`, T=256/320, tabela `lloyd`/`ema`. Sem treinamento de codebook aqui.

## 3) CPU vs GPU
GPU: forward, KL e quantização (float64). CPU só: estatísticas XᵀX em double, roteamento de experts, DP e `rate_bits` (analítico).

## 4) Números concretos
`NOISE_D=0.015`; damping 0.01; `OPS`: fp 1, lm 2, tr 3, rtn/gptq/gptaq 2, higgs 3 (assumidos); targets disk, laptop (1×2048), server (32×16384), npu (+2 bits/op); overhead trélis `(12−b)·m·n/T`; `16·m` de scale + `n` sinais + `m` rotação; `--bits 3.044`; SmolLM2 224 matrizes, ±10% (10–90%); grupos de 4; ≥8 tokens; seeds `1000i+100·block+j`.

## 5) Para o zylos
**Copiar:** protocolo isolado + held‑out nunca test; `rate_bits` (contabilidade exata de bytes → decisivo para SSD); congelar routing MoE e bucketing por frequência de token (experts frios a 2 bits); ablação uniform/shuffle; o truque `--options tr3` (medir 1 largura e extrapolar) para baratear ~8×; pesos por classe/dígito; hooks em grupos + `Stop`; tag `qwen35` já existe.

**Não serve:** carregar tudo em `rq.DEV` (56,8 B em float64 ≈ 450 GB — inviável); milhares de forward pass completos (itens × opções); `OPS` assumidos (na RTX 3050 de 6 GB o gargalo é dequant/occupancy — meça tok/s); KV 2–16 bits (baixo retorno); aditividade não verificada; ausência de formato de arquivo. Faltam: custo por tier real (VRAM/RAM/NVMe) e teto de pico de RAM.

— claude-opus-5-5 via GhostCLI · entrada 7020 / saída 4909 tokens
