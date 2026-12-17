<!-- modelo: claude-fable-5.2 -->
## 1. O que este código faz de verdade- `fp16_to_f32` / `f32_to_fp16`: conversão half↔float **manual** (bit-twiddling) com tie-breaking *round-to-nearest-even* para igualar F16C/`fcvt`. Em `aarch64` usa `__fp16` nativo.
- `h2f()`: lê 2 bytes como half.
- `dequant_row(type, src, y, n)`: **dequantização escalar de referência**, `switch` sobre `GT_*`: F32, F16, BF16, Q8_0, Q4_0, Q4_1, IQ4_NL, IQ2_XXS, IQ2_XS, IQ3_XXS, IQ3_S. É oracle, não kernel. **Faltam justamente os 4-bit "K"** (Q4_K/Q5_K/Q6_K) e Q4_K_m — o que você realmente usaria.- `act_quant(type, x, K, ActBuf*)`: quantiza **ativações** em blocos de 32 / 64 / 256 (`ACT_Q8`, `ACT_Q8B64`, `ACT_Q8K`).

## 2. Algoritmos, formato, qualidade, velocidade

O que existe: layouts de bloco (q8_0 = escala f16 + 32 int8; q4_0/q4_1 = 16 bytes empacotados nibble-a-nibble, com min+scale; IQ2/IQ3 = **codebook não-linear** + escala de sub-bloco + **bits de sinal empacotados** via `ksigns_iq2xs`/`kmask_iq2xs`, escalas derivadas de nibbles do próprio word). O que **não existe**: calibração, imatrix/importance matrix, alocação de bits por camada, KL, holdout, escritor de arquivo GGUF, SIMD/CUDA. "Quantizar e melhorar nós mesmos" não tem nada aqui.## 3. CPU vs GPU
100% CPU, portável, sem intrínseco. Em x86 (i5-13420H, Raptor Lake, AVX2/F16C, sem AVX-512) esse caminho `__fp16` nem compila — cairia no manual. Nada pede GPU; a GPU precisaria de kernel próprio, inexistente aqui.

## 4. Números concretos

Overhead por peso: Q8_0 = 34/32 = **8,5 bpw**; Q4_0 = 18/32 = **4,5**; Q4_1 = 20/32 = **5,0**; IQ4_NL = **4,5**; IQ2_XXS = 66/256 = **2,06**; IQ2_XS = 74/256 = **2,31**; IQ3_XXS = 98/256 = **3,06**; IQ3_S = 110/32×8 = **3,44**. Clamps: `127`, `iscale = -127/max`, escala `d = amax/127`.

## 5. Zylos: copiar e não copiar
**Copiar:**
- **Fórmula de orçamento**: 56,8 B × 4,5/8 ≈ **32 GB** > seus 23,7 GB de RAM. A 3,06 bpw ≈ **21,7 GB** cabe, mas sobra pouco p/ KV + Windows. Consequência: com MoE (3 B ativos/token), mantenha attn+shared em RAM/VRAM (6 GB na 3050) e **streaming de experts do NVMe com prefetch sobreposto** — o gargalo é PCIe/NVMe, não FLOPs.
- **Codebook não-linear + sinal empacotado + escala de sub-bloco**: é assim que 3–4 bits ficam utilizáveis.
- **`act_quant` com `s = sum·d` guardado em fp16**: preserva a soma do bloco, permitindo corrigir média sem segunda passada.
- **Protocolo de oracle**: escreva o dequant em Rust e valide bit-exato contra este C em ~10⁴ blocos aleatórios.

**Não serve:** este `dequant_row` escalar (uns GB/s por núcleo vs. dezenas GB/s necessários); ausência total de K-quants, calibração e métrica; o caminho aarch64.

— claude-fable-5.2 via GhostCLI · entrada 3975 / saída 3285 tokens
