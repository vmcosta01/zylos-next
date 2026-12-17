<!-- modelo: claude-opus-5-5 -->
## 1) O que este código faz de verdade
**Só inferência** — não há quantizador nem calibrador aqui, é um runtime que consome artefatos `qwen4-packed-1[-split]` já empacotados. Peças centrais: `_packed_matvec_or_matmul` (dispatch por formato: `fp16`→`F.linear`, `int8`→`int8_row_gemv`, `nvfp4r`→Hadamard de bloco-16 + `nvfp4_gemv`, RTR→`decode_trellis`, senão `decode_lm`); `PackedQwen4Linear` (com `lora_A/B`, `row_scale`, `user_loras`); `FusedPackedStage` (2–8 matrizes de mesma largura `n` em 1 launch); `PackedQwen4Embed` / `PackedQwen4LMHead` (vocabulário em buckets); `_fast_rht_in/out` (FWHT warp-shuffle na GPU, fallback bit-exato em PyTorch); `_PackedMatmul.backward` — transpõe a projeção **congelada** decodificando só a matriz atual.

## 2) Quantização, calibração, bits, formato, métrica

Nada de calibração, KL, holdout ou política de alocação neste arquivo: vive nos passos 2–7 (tooling de packing). Aparece apenas o **formato de destino**: int8 com escala, NVFP4 com bloco 16 + `block_scales` + `outer`, trellis/RTR (`rtr_wpr`, LUT) e `lmN` onde `int(fmt[2:])` é o número de bits no próprio nome. Em volta do peso há RHT com sinais (`s_in`/`s_out`) — processamento de incoerência estilo QuIP. Arquivo = safetensors + JSON: `head_meta.json`, `head_packed.safetensors` com `b{kb}.codes/scales/s_in/lut/rows/dense` e `row_to_bucket`/`row_to_local`. Velocidade: nenhuma medida, só pistas (`T<=6` → GEMV).

## 3) CPU vs GPU
**CPU:** lookup/dequant de buckets (`_ref_rht_*`, `decode_lm`), cópia ansiosa dos buckets, `ColdExpertBlobStore` (SSD/RAM), ring de KV int8 (`write_kv_q8_uva`), path de referência bit-exato. **GPU:** `DenseStageGEMV`/`packed_gemv`, FWHT warp-shuffle, Triton do GatedDeltaNet, lm_head fundido, CUDAGraph, KV via UVA.

## 4) Números

248K linhas no lm_head; 8 experts ativos; ~180 MB copiados de uma vez; LRU 4096 linhas ≤16 MB; fusão 2–8; `T<=6`; alinhamento `(n*k)%32==0`; bloco 16, eps 1e-6; "40 syncs de router e 640 loops Python por token" eliminados.

## 5) Para o zylos

**Copiar:** (a) *bucketing* do head com formato por bucket — é literalmente "bits por peça"; (b) pré-rotação FWHT + bloco 16 (dá para escrever em Rust); (c) o backward congelado + LoRA/`row_scale` — o único caminho realista de "melhorar" sem re-quantizar o base; (d) cópia ansiosa fora do mmap e caches estáticos; (e) KV int8 em ring.

**Não serve:** NVFP4 (tensor core só em Blackwell; a 3050 é Ampere sm_86 — viraria só formato de disco, com decode mais caro que int8); PyTorch+Triton+CUDAGraph em Windows (pool de grafo come os 6 GB); `packed_matmul` de prefill em tensor cores.

**Realidade do alvo:** 35B@4bit ≈ 18–20 GB; com 23,7 GB de RAM sobra pouco para KV+SO. Teto é banda: ~3B ativos ≈ ~2 GB lidos/token; DDR5 dual-channel real ~50–60 GB/s → **10–25 tok/s**, e expert frio em NVMe derruba para 1–5. zylos precisa de mmap + prefetch + eviction de hot-set de experts — e mirabilidade maior em ~14B@4bit.

— claude-opus-5-5 via GhostCLI · entrada 7381 / saída 4671 tokens
