<!-- modelo: claude-opus-5-5 -->
## 1. O que o código faz de verdade

- **`_run_full_attn_common`**: atenção full com *indexer* esparso (QSA). `compress(keys, group_starts)` faz média de `gs` chaves → `qwen4_rms_norm` → `_apply_partial_rope`, gravando em `cache.qsa_k_cmp`; o raw fica em `qsa_k_raw` (ring buffer, possivelmente host via `cache.uses_uva_host`/`_ring_buffers`). O ramo `dynamic` existe só para CUDA Graph replay: todo índice é dispositivo (`index_copy_`, `torch.where`), sem sincronia.
- **`forward_pass1`**: uma camada com hyper-connections (`attn_hc`, `mlp_hc`, `inj`, `fused_hc_combine`/`_combine_native`), PLE (`_run_ple_from_emb`), MoE (`self.mlp(h_in, routes=cache.automaton_routes)` — rota pré-decidida no host).
- **`Qwen4CUDAModel`**: engine dos formatos `qwen4-packed-1` / `-split`. Lê `manifest.json`, `config.json`, `luts.safetensors`, `steering.safetensors`, `layer_XX_packed.safetensors` + `layer_XX_meta.json`. `SplitRouters` troca o router do MoE por modo; `ColdExpertBlobStore` mantém experts frios em blob (env `LAMQ_QWEN4_COLD_EXPERTS=disk|resident`).- **`resolve_kv_mode` / `make_cache` / `_run_core_body` / `forward`**: orçamento de KV, cache, loop de camadas, logits, LoRA (`attach_adapter`).

## 2. Quantização / calibração / formato / qualidadeNão há nada disso aqui. Nenhuma calibração, nenhum KL, holdout, perplexidade, alocação de bits por tensor, nem laço de "melhorar o modelo". Só existem formatos KV `bf16/q8_0/q4_0/host_q8` e um layout "packed" opaco (LUTs). Velocidade: nada medido além do comentário `<0.15 ms` do embed em CPU.

## 3. CPU vs GPU

- **CPU**: `embed.lookup_cpu(ids_np)`, `PLETableReader` (tabela n-gram em RAM, `ple_ram_mb`), `ColdExpertBlobStore` de disco, decisão de router, `ids_np`.
- **GPU**: pesos dos layers, attention, MoE, `lm_head`, RoPE tables bf16. `resident` exige Triton.

## 4. Números concretos

`_ensure_rope` inicializa `max(8192, min(max_position_embeddings, 32768))` e dobra o tamanho; `_run_core_body` usa `x_emb.repeat(1,1,hc_count)` (4·H); KV: bf16 = `rows*2*head_dim`, `q8_0 = rows*(head_dim + 2*(head_dim//32))`, `q4_0 = rows*(head_dim//2 + 2*(head_dim//32))` (bloco 32, 2 B/bloco), `reserve = 3*GiB//4`; `ensure_verify_buffers(max_t=max(6,T))`.## 5. Para o zylos

**Copiar**: (a) `resolve_kv_mode` — orçamento com folga de 3/4 GiB e degradação bf16→q8→q4→host: exatamente o que a RTX 3050 6 GB precisa; (b) a fórmula de bytes por bloco 32 com 2 B de escala (fácil portar para kernel próprio); (c) `ColdExpertBlobStore` + LUTs/router常驻 em GPU: com ~3 B ativos em 4 bits (~1,7 GB) o resto fica em SSD/RAM; (d) embed em CPU fora do grafo e tabela PLE em RAM; (e) troca atômica de adapter com invalidação de graph cache; (f) tabela RoPE que dobra; (g) `return_wide_hidden`/`record_hist` para drafter MTP (ganho real de tok/s).

**Não serve**: gradiente/checkpointing/LoRA-alvo, CUDA Graph + Triton, e qualquer pretensão de "quantizar aqui" — este arquivo é só inferência.

— claude-opus-5-5 via GhostCLI · entrada 6402 / saída 2592 tokens
