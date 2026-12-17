<!-- modelo: claude-fable-5.2 -->
## 1) O que este código faz de verdade

**Infra de runtime, não de quantização.** Três blocos:

- **`Qwen4Cache.snapshot_cpu()` / `_snapshot_views()` / `restore_from_snapshot()`**: salva o estado recorrente em tensors CPU contíguos na fronteira de prefixo (`seen_tokens`, `rope_delta`, `kv_mode`), fatiando os buffers vivos (`buf[:, :, :n]`, `buf[:, :n // cfg.indexer_compress_ratio]`) para não copiar folga. Restaura validando comprimento, `kv_mode`, shape e dtype; com `uses_uva_host` chama `torch.cuda.current_stream().synchronize()` antes e depois (evita corrida de UVA) e reconstitui o ring buffer (`_ring_evicted_before`, `_fill_ring`).
- **`Qwen4DecoderLayer.__init__`**: monta a camada com `PackedQwen4Linear` (fmt/shape vindos de `layer_meta`, mais `lora_A/lora_B` e `stage4_row_scale`), `Qwen4GatedResidual` (hyper-connections) e `PackedQwen4MoE(..., cold_store=ColdExpertBlobStore)`. Caminhos `linear_attention` (GDN) e `self_attn`+indexer QSA; opcional PLE (`ple_reader`, n-gram).
- **`_run_gdn` / `_run_ple_from_emb` / `_run_full_attn_common`**: a matemática — delta-rule, conv1d dilated, QSA com indexer.

## 2) Quantização, calibração, KL, formato, velocidade

**Nada disso aparece aqui.** Não há calibração, alocação de bits por camada, KL nem holdout. Só *sinais indiretos*: `info["fmt"]` por tensor (precisão mista), `stage4_row_scale[li][sub]` (escala fina por linha/camada), `lora_A/lora_B` (canal de refit) e `ColdExpertBlobStore` (experts frios fora da VRAM). A definição do formato está em outro arquivo.

Velocidade: trilhos Triton `fused_qwen4_deltanet_decode_bt1`, `_verify_tk` (2≤T≤6, B=1), `_prefill` (T>1, 1 launch).

## 3) CPU vs GPU

**CPU/só-CPU:** `lookup_ple_cpu` (numpy: `compute_qwen4_ngram_ids_np` + `ple_reader.lookup_rows`, depois `.to(bfloat16)` → H2D por camada), `snapshot_cpu`, e o trilho de referência em `x.device.type == "cpu"`.
**GPU:** conv1d, rms_norm, Triton kernels, MoE, atenção; pesos em VRAM.

## 4) Números concretos

`ple_conv_w` `[8192, 1, 4]` → `[4, 8192]`; kernel conv = 4 (`st_len = 3`); verify `1≤T≤6, B==1`; `linear_key_head_dim == linear_value_head_dim`; `rep = n_value_heads // n_key_heads`; `S` em **float32**; `A_log/A_exp_neg/dt_bias` em fp32; pesos bf16; eps `1e-6` hardcoded em duas norms; `sqrt(hidden_size)`; `int64` para `seen_tokens`/`rope_delta`; dtype de saída do conv igualado entre prefill e decode.

## 5) O que o zylos copia / não copia

**Copiar (alto valor):**
- **Snapshot por fronteira de estado recorrente com validação estrita** — é exatamente o que permite pausar/trocar contexto sem travar o PC.
- **`record_hist` como oracle**: trilho lento, token-a-token, fp32, com ordem de redução fixa para casar com o decode de 1 token. Este é o *protocolo* de validação que falta para quantizar: comparar kernel rápido vs. referência camada a camada.
- **Estado recorrente em fp32 nunca quantizado**; Mistral 3B ativo exige isso.
- **`fmt` por tensor + `row_scale` + LoRA**: arquitetura pronta para bits mistos e refit local.
- **`ColdExpertBlobStore`**: encaixa em SSD+RAM+VRAM para 35B-A3B.

**Não serve:** loops Python por token (PLE e fallback GDN) — inaceitável com 6 GB; dependência de Triton (`HAS_TRITON`), frágil no Windows; UVA host com ring em WDDM → risco de stall por eviction; `_run_ple_from_emb` deslocando buffer com `.clone()` por token. E, repetindo: **nenhuma política de bits** — isso o zylos tem que escrever do zero.

— claude-fable-5.2 via GhostCLI · entrada 6860 / saída 2908 tokens
