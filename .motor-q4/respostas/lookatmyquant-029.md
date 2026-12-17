<!-- modelo: claude-fable-5.2 -->
## 1) O que este código faz de verdade

É **runtime de inferência**, não quantizador. Blocos:
- `PackedQwen4Linear` / `_forward_fast_t14`: caminho rápido só para `T<=6` (decode). `_flush()` agrupa até **8 buckets por formato** num `DenseStageGEMV` (um kernel para gate+up); o resto cai em `_packed_matvec_or_matmul` por bucket.
- `argmax_t1`: captura **CUDA Graph** para `lm_head(x).argmax()` com T=1, usado para *speculative drafting*.
- `PackedQwen4MoE`: 256 experts, shared expert com `FusedPackedStage`, router em **FP32** (`F.linear(x.float(), router_w)`) para não inverter top-k entre T=1 e T=4; `_routed` / `_run_one_expert` / `_grouped_expert_side` (prefill agrupado por expert via `packed_matmul`); `_RoutedExperts` recalcular um expert por vez no backward.
- `_init_fast_cuda_moe`: `MoESideGEMV` single-launch, `slab_of/loc_of` por expert, `s_out/s_in/s_blk` como tensores `(E, ·)`.
- **`ColdExpertBlobStore` + `is_split`/`hot_slot`**: experts fora da GPU são construídos sob demanda (`_build_cold_expert` → `build_expert_slabs`) e `_active_routes` chama `cold_store.begin_layer_access(...)`.

## 2) Quantização, calibração, alocação, métrica**Não estão aqui.** Só aparece o *contrato* do formato: `gu_fmt/dn_fmt` como arrays `numpy` int8 por expert, `FMT_TO_ID/FMT_PARAMS`, `codes+scales+lut`, `block_scales/outer/s_blk` (NVFP4), `unpack_signs_np` para **rotação de sinais (RHT)** in/out, e *ganchos* de correção pós-quantização: `lora.{layer}.{sub}.A/B` e `stage4_row_scale`. Nada de KL, holdout, perplexity, nem decisão de bits por tensor.

## 3) CPU × GPU

- **GPU**: todos os kernels, CUDA Graph, router top-k, RHT (`_fast_rht_in`, `_block16_rht_in`), `rht()` com mask.
- **CPU / sincronização**: `_active_routes` faz `indices.cpu().numpy()` + `np.unique` → **sync por camada** (quebra o "zero-sync"); `_build_cold_expert` dequantiza em numpy e copia com `torch.tensor`. Prefill longos: `torch.where(...)`/`nonzero` e `group_by_expert`.

## 4) Números concretos
`0.55 ms` (graph) vs `1.1 ms` (eager); `T<=6`; 8 buckets/stage; `GROUPED_MOE_MIN_PAIRS_PER_EXPERT=64` e `E=256` → precisa de `N*K ≥ 16384` pares; `GROUPED_MOE_MAX_TOKENS=2048`; troca para bloco de 64 tokens se média `>32` pares/expert; `_row_blocks` limita temporários a `1<<22 // D`; `s_blk` shape `(E,16)`; 2 warmups + capture em stream lateral.

## 5) O que o zylos copia / o que não serve

**Copiar (ideia/protocolo):**
1. **hot/cold por expert** com store chaveado por `(layer, expert)` — é exatamente SSD+RAM+GPU. Melhorar: *prefetch* usando o router da camada N+1 para não pagar o sync de `_active_routes`.
2. **Metadado de formato por expert** (`gu_fmt[e]`) — o mecanismo certo para dar mais bits aos experts que a calibração apontar como importantes.
3. **RHT de entrada/saída** antes de quantizar (barata, suaviza outliers) e **router em FP32**.
4. **CUDA Graph em T=1 + speculation**: em GPU pequena o launch overhead domina; aqui deu ~2×.
5. **LoRA/`row_scale` por camada** como correção pós-quantização — é o gancho para "melhorar o modelo depois".6. `_row_blocks` (vocabulário grande não estoura VRAM) e `_RoutedExperts` (backward com memória limitada) se quiser treinar no mesmo runtime.

**Não serve:**
- **`nvfp4r`**: FP4 exige Hopper/Blackwell; a RTX 3050 (Ampere sm_86) não tem. Use int4 com kernel estilo Marlin.
- Caminho *grouped*: limiar 16384 pares nunca dispara em decode A3B — código morto para você.
- `_init_fast_cuda_moe` move **todos** os `codes/scales` para o device na construção do layer; contradiz streaming de SSD (você precisa mmap/pinned host).
- LUTs por formato + 256 experts: blow-up de memória pensado para VRAM folgada.
- Nenhuma mé

⚠️ resposta CORTADA no teto de max_tokens; aumente max_tokens se precisar do resto.

— claude-fable-5.2 via GhostCLI · entrada 7061 / saída 3000 tokens
