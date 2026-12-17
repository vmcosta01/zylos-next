<!-- modelo: claude-fable-5.2 -->
## 0. Aviso importante
Isto é **só um header** (`#pragma once`, só declarações). Não há implementações — logo, **não existe aqui algoritmo de quantização, calibração, KL, holdout, perplexidade, medida de qualidade ou números de tok/s**. Nada disso dá para "copiar" deste trecho.

## 1. O que o código realmente é
- **Parser GGUF**: `gguf_open`, `gguf_kv/arr_*`, `gguf_find`; nota `gguf_open_raw` = "drop resident pages + page cache of the mapping, no readahead" (mmap com evicção controlada).
- **Layout de pesos**: `Mat` (fmt, M, K, stride, `data`) com formatos `NF_Q4X4/Q2R/Q3R/Q8S/Q4S/Q4SA/NVQ2/IQ4X4…`; `Act`/`act_quant` para ativações `ACT_F32/Q8/Q8K/Q8B64`; `dequant_row` de referência.
- **Motor de decode**: `model_load`, `forward`, `state_new/reset`, `mat_mul_rows`, pool de threads (`pool_init/run/add_extra`, flag `pool_wide`).
- **Arquitetura no `Layer`**: atenção linear (GDN: `qkvz, ba, ssm_out, conv_w`), atenção full (`wq/wk/wv/wo`), **QSA** (`idx_q/idx_k`, `iq_w/ik_w`), PLE (`ple_*`), MoE (`router`, `e_gate/up/down`, `nvq_exps`), **MTP** (`mtp_forward`, `spec_commit`) e imagens M-RoPE (`NordImg`).
- **Offload**: `nord_gpu_setup/start/wait`, `nord_dsp_*`, com campos `void *gpu; int gpu_r0;` — GPU/DSP só carregam linhas `[gpu_r0, M)`, o resto roda em CPU (`r_cpu` marca o corte).

## 2. Números concretos do arquivo
`NORD_MAXT=128`, `NORD_MAXV=16` (drafts ≤15; forwards longos rodam em sub-blocos de 16, "bit-identical"), blocos de **64** (Q4S), **32** (Q8), **256** (Q8K), **512 B** de codebooks NVQ2 (`nvq_blob_bytes = 512 + M*stride`), KV em `uint16_t` (fp16), `qsa=4`, `NORD_MAXIMG=8`, 11 contadores `prof_t/prof_bytes` + `mtp_prof[9]`.

## 3. CPU vs GPU
CPU: tudo — dequant, GDN/PLE/router, pool de threads, KV fp16. GPU/DSP: **opt-in**, por faixa de linhas; sem `gpuglue.c`/`dspglue.c` compila só-CPU.
## 4. O que o zylos deve copiar
1. **mmap com evicção de page cache** (`gguf_open_raw`): exatamente o padrão para um modelo de ~30 GB (56,8 B × ~4,25 bits) sobre um NVMe com 23,7 GB de RAM.
2. **Offload parcial por faixa de linhas** (`gpu_r0`/`r_cpu`): permite SSD+RAM+GPU em pipeline sem copiar o modelo todo.
3. **Blocos X4 (4 linhas intercaladas por bloco)**: escala amortizada e melhor prefetch — boa ideia de layout em x86.
4. **`pool_wide`**: threads extras **só no prefill**, decode com poucas threads — a receita para "não travar o PC".
5. **Ativação quantizada com ponteiro por token** (gather grátis no MoE) e **`state_copy_prefix`** (cache de prefixo, `max_ctx` diferente).
6. **Verificação especulativa bit-idêntica** (sub-chunk de 16) e **profiling por estágio + bytes** — base empírica para decidir bits por camada.

## 5. O que não serve- **DSP HVX** (`dspglue.c`): Hexagon de Snapdragon, inexistente no i5-13420H.
- **IQ2/IQ3 XXS e NVQ2** calibrados para mobile/Hexagon; em x86+CUDA vale reusar `ggml`/llama.cpp em vez de reimplementar.
- `MAXT=128`/`MAXV=16` são mínimos para desktop; sem paged-KV, sem batch de sequências.
- **Nada aqui quantiza ou "melhora" o modelo**: é inference-only. Quantização + ajuste fino precisam de pipeline externo (treino/distilação); o máximo que este header oferece como insumo é o layout de blocos e a instrumentação de custo.

— claude-fable-5.2 via GhostCLI · entrada 3931 / saída 2417 tokens
