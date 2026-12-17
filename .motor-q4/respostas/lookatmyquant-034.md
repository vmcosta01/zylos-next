<!-- modelo: claude-opus-5-5 -->
## 1) O que este código faz de verdade

É **runtime de inferência**, não ferramental de quantização. Quatro itens:
- `_verify_sampled(...)` (cauda): verificação especulativa por **resampling** — compara `draft_probs` vs `target_probs`, desenha na `multinomial` e escala o resíduo por `residual/peak` quando duas linhas quase idênticas diferem só por arredondamento.
- `load_qwen4_cuda(...)`: constrói `Qwen4CUDAModel` + tokenizer (`local_files_only`). Os parâmetros `router_mode`, `ple_ram_mb`, `kv_mode`, `ple_table`, `cold_cache_mb` são a *superfície de orçamentação* de memória (RAM/SSD explícitos).
- `load_qwen4_drafter_cuda(...)`: dispatch por formato de arquivo (`qwen4-mtp-1` → head MTP nativo; `qwen4-drafter-nvfp4r-1` → drafter NVFP4).
- `stream_qwen4_cuda(...)`: loop de geração — prefill em chunks, prefix cache, CUDA Graph, drafter, rollback de KV, decoding restrito por autômato (`_CUDAAutomatonController`).## 2) Quantização, calibração, bits, formato, qualidade

**Não existe aqui.** Nenhuma rotina de calibração, KL, holdout, alocação por tensor, KL-aware mixed precision, nem writer de arquivo. Só *tags* de formato lidos. Este trecho é irrelevante para "quantizar e melhorar o modelo" — ele consome o artefato que alguém já quantizou.## 3) CPU vs GPU

- **GPU**: `prefill`/`forward`, `lm_head` (incl. `argmax_t1`), amostragem com `torch.Generator(device=...)`, CUDA Graphs, kernels Triton, `_CUDAAutomatonController`.
- **CPU**: tokenizer, orquestração, `torch.tensor([[token]])`, `cache.snapshot_cpu()` para o prefix cache, `.item()`/`.argmax().item()` (syncs), n-gram lookup de host.

## 4) Números concretos
`max_tokens=256`, `prefill_chunk=512`, `top_p=1.0`, `temp=0.0`, `draft_steps` padrão 2 → largura de verify fixa `T=draft_steps+1`; `max_needed = prompt+max_tokens+64`; `init_cap = min(max_needed, max(2048, prompt+1024))`; `ensure_verify_buffers(max_t=max(6, draft_steps+1))`; métricas `prompt_s`, `rounds_s`, `decode_tokens`, `tokens_per_check`, `prompt_cached_tokens`.

## 5) Para o zylos

**Copiar (ideias/protocolos):**
- **Orçamento explícito de camadas** (`ple_ram_mb`, `cold_cache_mb`, `kv_mode`): exatamente o que 6 GB de VRAM + 23,7 GB de RAM pede — experts quentes pinados, experts frios em NVMe, teto de KV. Em Rust, faça isso como *scheduler* de paging, não como pagefile.
- **Drafter MTP nativo** em vez de treinar segundo modelo: quase grátis para MoE 3B-ativo.
- **Rollback O(1) de KV** (`record_hist` + `rollback_verify`) e resync do KV do drafter (`d_kv.truncate(d_base+1)`) — sem isso, verify caro mata a GPU.
- **Fixar a largura de verify** para não recompilar kernels (crítico em laptop Ampere); prefill em chunk para limitar pico de ativação.
- **Truque `residual/peak`** na aceitação amostral; e expor `tokens_per_check`.

**Não serve:** todo o caminho CUDA/Triton/`torch` (zylos não herda nada, só o algoritmo); os `.item()` por passo de draft (sync por token em PCIe laptop); o prefix cache que serializa tensors inteiros de KV para CPU — com pesos já comendo RAM, isso vira thrash; e a alias `Qwen4PackedModel` (sem conteúdo). O *routing* de experts não aparece no trecho 7.

— claude-opus-5-5 via GhostCLI · entrada 3654 / saída 2802 tokens
