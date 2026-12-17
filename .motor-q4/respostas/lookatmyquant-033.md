<!-- modelo: claude-fable-5.2 -->
## 1) O que este código faz de verdade

É **runtime de inferência**, não quantização.
- `forward` (fim): CUDA Graph para decode, só se `B==1` e `1<=T<=6`; faz 2 warmups em stream lateral (inicializa Triton/cuBLAS), `cache.clone_state()` → capture → `restore_state(snap)` (para o graph não sujar o KV), depois `g.replay()`. `cg_key` indexa T, sparse-QSA, budget do indexer, mrope, posição do anel.
- `prefill()`: consome o prompt em **chunks de 512**; em todos exceto o último chama `forward(..., logits_mode="none")` → nunca materializa logits do vocabulário. Suporta `inputs_embeds`/`image_embeds`, `position_ids_3d`, `rope_delta`, `save_prefix`.
- `Qwen4DrafterCUDA`: drafter Eagle‑3 de 2 camadas (51,9 MB em `nvfp4r`) que **reusa embed e lm_head do alvo**; `step()` retorna o hidden RMS‑normalizado.
- `_verify_sampled`: speculative decoding **exato** — `(uniforms < p/q).cumprod(0).sum()` dá o prefixo aceito; a correção usa a linha `n_match` da matriz de verificação. (O trecho corta em `peak`, não dá para ver o fechamento.)

## 2) Quantização / formato / qualidade / velocidade

- Só **consumo**: `decode_nvfp4(codes, block_scales, outer)` + escala por bloco `s_blk` + rotação Hadamard `H16` de bloco‑16. Arquivo `drafter_4bit.safetensors` com `<linear>.codes/.block_scales/.outer/.s_blk`.
- **Zero** calibração, alocação de bits por componente, KL, holdout ou perplexidade neste trecho. Nada para "melhorar o modelo" aqui.
- Velocidade: única alegação, "<1 ms para 3 steps de drafting".

## 3) CPU vs GPU

- **CPU**: `lookup_ple_cpu` por camada a cada passo (H2D com `non_blocking`); `snapshot_cpu()` do KV do drafter; fallback sem CUDA (`PackedQwen4Linear` desquantizando por operação).
- **GPU**: dequant **único no load** → `fc_fuse`, `qkv`, `gate+up` fundidos em BF16 (~184 MB de VRAM), GEMV cuBLAS, CUDA Graph. Exige torch/CUDA e folga de VRAM.

## 4) Números
51,9 MB → ~184 MB BF16; KV drafter ~4 KB/token, `max_seq=2048`, crescimento `min(cap*2, cap+4096)`; chunk 512; T≤6; 2 warmups; atenção em blocos 16 queries × 2048 KV; `scale=dim**-0.5`, eps 1e‑6; `default_draft_steps=2`.
## 5) zylos: copiar vs. evitar
**Copiar** (portável, vira Rust easily):
- Chunking de prefill + logits só no último chunk (crítico com 6 GB).
- `_verify_sampled`: matemática pura, spec‑decode lossless, ~50 linhas.
- Padrão "desquantizar uma vez os tensors quentes, manter o resto empacotado" — exatamente SSD→RAM→GPU.
- `_drafter_attention` com softmax online em blocos fixos → memória constante.
- `truncate/snapshot/restore` do KV (reaproveitar prefixo sem re‑prefill).
- Drafter minúsculo reusando embed/lm_head: bom para MoE 3B‑ativo.

**Não serve**:
- CUDA Graph/Triton/torch: B=1, shapes estáticas, e 6 GB com WDDM não dão folga de capture.
- nvfp4 como *aceleração*: RTX 3050 Laptop é Ampere (sm_86), **sem FP4 em tensor cores** — é só formato de disco; você sempre dequantiza para BF16/FP16.- Para quantizar/calibrar: procure os parts 1–5 ou `tools/`.

— claude-fable-5.2 via GhostCLI · entrada 6674 / saída 4509 tokens
