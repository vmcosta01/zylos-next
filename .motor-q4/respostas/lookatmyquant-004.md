<!-- modelo: claude-opus-5-5 -->
## 1) O que este arquivo faz de verdade
É **orquestração**, não o algoritmo: `quantize.py` roda o modelo via `transformers`, captura a entrada de cada matriz com hooks (ordem sequencial real) e despacha em `word()` para `opgraph.codes/methods/nested` — o núcleo de quantização **não está neste trecho**. Peças visíveis: `parse()` (regex nome→família,bits,cross-term), `Dense` (reconstrução densa + `rate_bits()`), `word()`/`higgs_word()`, `embedding_buckets()`, `frequency_order()`, `softmax_fisher()`, `head_inputs()`, `embedding_environment()`, `embed_word()`, `RowColScale` (SU/SV do QTIP), `SoftCode`+`gsq_refine()` (GSQ com Gumbel-Softmax, ±2 níveis) e `finetune()` (QTIP por camada, Adam, melhor época no held-out). `compiler.py` dá **um programa por matriz** + bucket por frequência no embedding + largura de KV.

## 2) Algoritmos, formato, métricaFamílias: `rtn4/gptq4/gptaq4`, `lm4/lm4x` (Lloyd–Max + LDLQ), `tr3/tr3x/tr2x` (trellis), `higgs2/3/4` (data-free), `ter3`, `fp16`, e `mean/prng/zero` p/ embedding. Calibração: 64 janelas de WikiText-2 ou FineWeb-Edu (`--calib-source`), `LAM=0.1` no cross-term. Bits contados explicitamente: escalas linha/coluna em 16 bits, lineares <64 dim em fp16 e contados, RMS 16 bits/grupo no HIGGS. Métrica: **MSE de saída de camada** no treino/guarda, ppl + KL no holdout (no eval, não aqui). **Nenhum cronômetro/throughput** — só qualidade. Formato: JSON de plano (`results/qwen35/lm4x.json`), sem bitstream empacotado.
## 3) CPU vs GPU
`DEV = cuda|mps`, "cpu só p/ testes" (MPS sem float64). **Tudo** — hooks, ajuste de códigos em float64, trellis, GSQ/FT com Adam — pede GPU. Não há tiering RAM/SSD/GPU, nem mmap de pesos (só do corpus FineWeb).

## 4) Números
SmolLM2: lm4 15.98@4.02b, lm4x 15.94, tr3 16.90@3.04b, tr2x 23.89@2.05b (ppl). HIGGS: grupos 1024 (2560→512, 11008→256), grade 256 pontos (p=2). Hadamards runtime: 256/cabeça attn, 128 DeltaNet, 512 down_proj; trellis 256 linhas. Embedding: 49152 linhas → 9 buckets (256,256,512,1024…; dois de 16384). GSQ: lr 1e-4/5e-5, tau 2.0→0.05, gain 100→500. FineWeb ~1M tokens.

## 5) Para o zylos
**Copiar:** (a) **plano JSON por matriz** — reproduzível e barato de reexecutar por expert; (b) **expert a expert com tokens roteados** + `frequency_order`/`softmax_fisher` para ranking → frio em `tr3`, quente em `lm4x`/fp16; (c) **buckets do embedding** com Hadamard *só na dim hidden* (1 linha ainda decodifica sozinha — essencial p/ SSD); (d) **`rate_bits()` e contabilidade de bits** → base do orçamento VRAM/RAM/SSD; (e) **protocolo holdout + "só mantém se melhorou"**; (f) **HIGGS como fallback data-free** (quantiza shard no momento, sem calibração); (g) `RowColScale`+FT por camada como loop de "melhorar o modelo".
**Não serve:** FT/GSQ/trellis/LDLQ em float64 com modelo de referência residente (35B bf16 ≈ 114 GB ≫ 23,7 GB + 6 GB); a rotação quarot/pinned é de Qwen3.5 (DeltaNet); Hadamards por token custam latência na 3050; calibração de 64×512 tokens é minúscula e não captura roteamento de MoE. Falta exatamente o que o zylos precisa: orçamento de memória e paginação por expert.

— claude-opus-5-5 via GhostCLI · entrada 7437 / saída 3568 tokens
