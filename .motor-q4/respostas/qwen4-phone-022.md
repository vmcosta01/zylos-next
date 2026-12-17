<!-- modelo: claude-opus-5-5 -->
## (1) O que este código faz de verdade
- **`qsa_select`** (trecho inicial): projeta `x`, grava K em fp16 (`f32_to_fp16`), faz pool de blocos de `P` posições (`ikp`), RMS-norm + RoPE (`rope`/`rope3`) e roda `qsa_score_unit`/`qsa_pick_unit` para escolher top‑k "células" por token. Retorna 0 (dense) se nenhum token passa do top‑k.
- **`attn_unit`**: GQA com softmax online, gate de saída `acc*sigm(gate)`, e respeita a lista de células (atenção esparsa). **`layer_attn`**: QKV via `quant_rows`+`run_mm`, QK‑norm por cabeça, KV cache fp16.
- **`layer_ffn`**: MoE — router f32, top‑k com dedup (`used[]`), gate sigmoid do expert compartilhado; agrupa tokens por expert único (`uo[]`) para GEMM em lote; `NORD_ESKIP=tau` descarta experts de peso baixo (mantém top‑1, renormaliza); `NORD_ROUTELOG` conta picks por (layer, expert) e despeja p/ `tools/nvqrank -c`; `NORD_COLDLAST` + `madvise(MADV_WILLNEED)` pré‑busca experts que estão em flash.
- **`layer_ple`**: embeddings n‑gram por hash, gate `sigm(sign·√|s|)`, conv depthwise causal sobre `ple_state`.
- **`forward`**: hyper‑connections (`hc_mix`/`hc_combine`, `hc_fuse` com combine adiado em `pend`), pula o head (`logits==NULL`) nos chunks de prefill. **`mtp_forward`**: cabeça MTP para speculative decoding.

## (2) Quantização / calibração / qualidade / velocidade

É **runtime de inferência**, não quantizador: só há `quant_rows`, `quant_rows_b`, `dequant_row`, `mat_act_type`, `gt_row_bytes`. Bit por peça **não** está aqui — o insumo de calibração é `rl_cnt[64][512]` (frequência de roteamento) que alimenta o `nvqrank`. Formato: blob mmap com parte em "arena" (RAM) e parte em flash (`nvq_blob_bytes`, `--nvq-hot`). **Nenhum KL, holdout, ppl ou loss.** Velocidade: `prof_t[]`/`prof_bytes[]` por estágio, `nord_cold_hits`, `nord_uexp`, `eskip_tau`.

## (3) CPU vs GPU100% CPU: `pool_run` (threads) e NEON **só** sob `__aarch64__` (`float16x8`, `vfmaq_f32`); no x86 cai em loop escalar com `fp16_to_f32`. Zero CUDA — a RTX 3050 não é tocada.

## (4) Números concretosPágina 4096 / 8192 (`~(uintptr_t)4095`); `rl_cnt[64][512]` → máx 64 camadas e 512 experts; `sel[][16]` → top‑k ≤ 16; `pk[512]`, `acc[512]`; clamp `6.103515625e-5f` = 2⁻¹⁴; `1e-6` no sqrt; MTP processa 4 tokens/vez; `prof_t[9]`. Nenhum tok/s.

## (5) O que o zylos deve copiar / não serve

**Copiar:** o route‑log → alocação de bits por expert (crucial num A3B); tiering arena/RAM+NVMe com `WILLNEED` e ordem *cold‑last* para sobrepor I/O ao cálculo; agrupar tokens por expert (GEMM em lote); pular o head no prefill; fp16 KV + pool de blocos como indexer barato; `eskip_tau` como dial qualidade/velocidade; contadores de bytes por estágio (roofline).
**Não serve:** o caminho NEON (i5‑13420H é x86 → AVX2/VNNI); `madvise`/mmap Linux (no Windows: overlapped I/O + `PrefetchVirtualMemory`); arrays estáticos gigantes (`utok[8*MAXT][MAXT]`, `ax[8*MAXT]`) e `memmove` por token (use ring buffer) com só 23,7 GB; e não há nada para "quantizar e melhorar o modelo" — falta todo o lado de treino/KL/holdout, que o zylos teria de escrever.

— claude-opus-5-5 via GhostCLI · entrada 9848 / saída 4451 tokens
