<!-- modelo: claude-fable-5.2 -->
## 1. O que este código faz de verdade

É **runtime de inferência**, não treinamento. `PackedQwen4MoE` executa uma camada MoE: expert compartilhado com gate/up fundidos (`FusedPackedStage`, `FusedPackedStage` + `shared_gate_w` em FP32), router top‑k em FP32, e `_routed`/`_run_one_expert` dequantizando só os experts escolhidos. `PackedHead`/`_forward_fast_t14` é o `lm_head` com *buckets* por formato. `_RoutedExperts` (`autograd.Function`) existe só para backward: recalcula **um expert ativo por vez**.

## 2. Quantização, calibração, formato, métricas, velocidade

**Não há** algoritmo de calibração, busca de alocação de bits, KL, holdout, especificação de arquivo nem tokenizer aqui — é só *consumo* de artefatos já quantizados (e nada nomeia o Qwen4‑35B‑A3B). Aparece a **taxonomia**: `FMT_TO_ID`/`FMT_PARAMS`/`ID_TO_FMT`, `fp16`, `nvfp4r` (FP4 com `block_scales` de 16 + `outer`), formatos `lm*` com LUT, trellis; códigos empacotados + scales + LUT + rotações RHT de ±1 (`_fast_rht_in`, `_block16_rht_in`, `unpack_signs_np`, `s_in`/`s_out`). A escolha de formato é **por camada, por lado** (`exp.gu.<fmt>` vs `exp.dn.<fmt>`) **e por expert** — os ganchos de bits mistos existem, a política não. Checkpoint parece safetensors‑like com `layer_meta` e `model.language_model.layers.N...`.

## 3. CPU vs GPU

**CPU**: `_active_routes` faz `indices.cpu().numpy()` + `np.unique`/`np.where` (sync a cada camada); `ColdExpertBlobStore.get_expert_device` busca experts "frios" e monta slabs no device.
**GPU**: Triton (`packed_matmul`), `DenseStageGEMV`, `MoESideGEMV`, CUDA Graph. `_init_fast_cuda_moe` só liga com `device.type=="cuda" and not is_split`.

## 4. Números concretos

`argmax_t1`: **~0,55 ms (graph) vs 1,1 ms (eager)**; caminho rápido p/ **T≤6**; **8** matrizes por stage; `_row_blocks` limita temporários a `(1<<22)//D`; `GROUPED_MOE_MIN_PAIRS_PER_EXPERT=64`, `GROUPED_MOE_MAX_TOKENS=2048`; bloco RHT **16**; `pairs > n_local*32`; **2** warmups + sync antes de capturar; router FP32 contra tie‑flip BF16 T=4 vs T=1 em 256 experts.

## 5. Zylos: copiar / não copiar

**Copiar**: (a) `ColdExpertBlobStore` + `begin_layer_access` — é exatamente o tiering SSD/RAM/VRAM que 3B ativos pede; (b) sentinel `slot = -1` = expert frio; (c) RHT ±1 antes de quantizar (suprime outliers, reversível, barato); (d) layout indexado por formato/lado/expert — torna alocação de bits uma tabela; (e) `_RoutedExperts`: backward recalculando um expert por vez para caber em 6 GB; (f) router em FP32 e determinismo decode/prefill (crítico em MoE).

**Não servir**: kernels Triton/CUDA (não portáveis a Rust — use GGML/candle); `nvfp4r` exige tensor core FP4 (sm_89+), e a 3050 é Ampere sm_86; o caminho "zero‑sync, tudo residente" é inviável em 6 GB; o sync `.cpu()` por camada vai travar o PC.

**Falta você escrever**: calibração, KL/holdout, formato de arquivo e busca de bits.

— claude-fable-5.2 via GhostCLI · entrada 7061 / saída 4941 tokens
