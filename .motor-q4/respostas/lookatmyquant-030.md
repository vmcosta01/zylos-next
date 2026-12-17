<!-- modelo: claude-opus-5-5 -->
## 1) O que este código faz de verdade

- **`_repack_packed_linear_to_int8_cuda()`**: no load, decodifica linears rotacionados (`decode_lm(..., int(fmt[2:]))`), desfaz as RHTs (`_fast_rht_out` com `s_in`/`s_out`), aplica `row_scale`, concatena `extra_rows` (o `block_inject`) e reempacota **INT8 simétrico por linha**.
- **`Qwen4GatedResidual`**: em `__init__` decide se repacca (só CUDA, `not exact`, `dn` e `up` ambos `lm5/lm6/lm8`, `m,n ≥ 256`, sem LoRA) e cria *views* `_dn_i8[:dn.m]` e `[dn.m:]` para down+inject num único buffer. `__call__` tem dois caminhos: rápido (`int8_row_gemv` + `fused_silu_div` + `fused_hc_mix_and_inj`) e `exact`/grad, que é o caminho de referência.
- **MoE (fim do trecho)**: `_fast_moe_slice` para `N ≤ 64`; senão fatia em blocos de `GROUPED_MOE_MAX_TOKENS`; em `torch.cuda.OutOfMemoryError` desliga `grouped` e tenta de novo; último recurso, loop por rota com `index_add_`.
- **`Qwen4Cache`**: buffers pré-alocados por camada. KV `bf16/int8/uint8` via `quantize_kv` com escala por bloco de `head_dim//32`; modo `host_q8` usa UVA (`probe_cuda_uva`) + ring int8 em VRAM, ou `HostKVStaging`; `gdn_conv/gdn_rec` (fp32), `ple_ctx` (numpy), `ensure_capacity`, `rollback_verify`, `clone_state/restore_state`.

## 2) Quantização, calibração, formato, métrica

Só quantização **de inferência**: `sc = amax/127` (fp16), `round().clamp(-127,127)`, `clamp_min(1e-8)`. **Não há** calibração, KL, holdout, busca de alocação de bits nem formato de arquivo aqui — "bits por peça" aparece só como escolha de `fmt` e o corte ≥256. Velocidade: "0 FWHTs", views economizando cópia.

## 3) CPU vs GPU

Exige CUDA: repack, `int8_row_gemv`, `write_kv_q8_uva`, ring UVA. Roda em CPU/host: `Qwen4Cache` (default `device="cpu"`, `pin_memory` só se houver CUDA), `ple_ctx` numpy, MoE de referência.

## 4) Números

`127.0`, `1e-8`, `≥256`, `N ≤ 64`, `max(8, 2*gs)`, `min(cap, 4096)`, `head_dim//32`, `max_t=6`, `max_seq=2048`, batch 1, **−7 MB VRAM**.

## 5) Para o zylos

**Copiar**: (a) o padrão *try fast → OOM → degrada para lento* com fatiamento por orçamento de tokens — é literalmente o "não travar o PC"; (b) KV pré-alocado com crescimento `cap + min(cap, 4096)` e *ring* quente em VRAM sobre KV q8 em RAM pinned: esse é o esqueleto do tiering VRAM→RAM→SSD que você quer; (c) manter um caminho `exact` para diff numérico contra o rápido (melhor verificação de runtime que KL); (d) a fórmula INT8 por linha e a escala por bloco de 32.

**Não serve / cuidado**: nada aqui calibra, aloca bits nem quantiza de verdade (procure em outros arquivos); kernels Triton/UVA e `bfloat16` hardcoded não portam direto para Rust nem são seguros na 3050 (tenha fallback fp16); e o repack 5→8 bits **aumenta** footprint — só compensa por velocidade de GEMV, não por memória, algo crítico com 6 GB e ~18–20 GB de pesos. Falta ainda um governante de orçamento (limite de pinned, prioridade de cópia) — ausente no código.

— claude-opus-5-5 via GhostCLI · entrada 6726 / saída 4835 tokens
