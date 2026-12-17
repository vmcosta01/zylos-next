<!-- modelo: claude-opus-5-5 -->
## 1. O que o código faz de verdade
- **É um pipeline bash/python/C de *build de artefatos*, não runtime.** `llama-imatrix` (§2.1), `llama-quantize` (§2.2), `tools/prune_experts.py`, `tools/gextract`, `nvq_convert.py`/`nvq_core.py`, `s3/train_kd.py`+`s3/nvq_model.py`, `tools/dquant` (Q4S/Q4T/Q8S), `tools/requant-l` (Q2R), `tools/nvqrank`, `mtp_extract.py`, `nordchat.c` (server OpenAI-compat + SSE).
- **Truque central:** trunk GGUF + *sidecars* `--dense a,b,c,d` onde "o primeiro arquivo que tem o tensor vence" → é uma **política de colocação de memória** disfarçada de lista de arquivos.
- **NVQ2 = VQ 2-dim, códigos de 4 bits, 16 codebooks de 16 entradas por grupo de 32 pares, escala por linha** → ~2.13–2.16 bpw. `train_kd.py` mantém os **códigos congelados** e treina scales+codebooks com loss **KL contra logits do teacher Q8 através do modelo completo**.## 2. Quantização, calibração, bits, formato, métrica
- Calibração: `calib.txt` (1.023.495 B, código+chat+docs), `llama-imatrix -c 512 -b 512 --chunks 300 --output-frequency 50`.
- **Alocação explícita por tensor** (não automática): `ffn_{gate,up}_exps=iq2_xxs`, `ffn_down_exps=iq2_xs`, `per_layer_token_embd=iq4_nl`, `hc_*=q8_0`, `conv1d=bf16`, resto Q4_0.
- Podagem: score `sqrt(Σ in_sum2)` do imatrix em `ffn_down_exps`, top-K por camada.
- Queda/temperatura: `NORD_ROUTELOG` em 32 prompts (~4.064 tokens), `NVQ_PRIOR=0.02`, 192 mais quentes em hugepages; verificação: **2,29% de escolhas frias, 7,33 experts frios/token**.- Qualidade: `llama-perplexity --kl-divergence -c 512 -b 2048`, reporta **Mean PPL(Q), Mean KLD, Same top p, 99% KLD**; `run_kld.sh` = métrica dev, `run_kld_ho.sh` (ho60, texto nunca calibrado) = **gate de embarque**. Velocidade: **praticamente ausente** (só 94 min de treino, ~37 min de NVQ2).

## 3. CPU vs GPU
- **GPU (~97 GB):** imatrix (`-ngl 99`), logits do teacher, treino `s3`, avaliação KL. `gpu_wait.sh` exige ≥20 GB livres.
- **CPU (12–16 threads):** quantize, prune, gextract, dquant, requant-l, mtp_extract.
- **No seu alvo:** imatrix e forward rodam em 6 GB de VRAM com chunks pequenos; mas **teacher Q8 (59,4 GB), logits (12,66 GB ×3) e fake-quant (~60 GB) não cabem** nem em 23,7 GB de RAM.

## 4. Números
59.402.710.432 → v0-full 22.031.314.528 → e192 19.850.276.448; nvq2 8.635.026.256 (2,14 bpw); total **30,36 GB** (29,95 sem o sombreado). PPL: 4,11 / 2,167 / 3,023. Modelo: 40 camadas (30 DeltaNet), embd 2048, vocab 248.320, 256 experts top-8, PLE ~11,5 GB.
## 5. Copiar vs não copiar
**Copiar:** trunk+sidecars como política de colocação (RAM/GPU/SSD); imatrix (ou reimplementar em Rust: soma de quadrados por canal); tabela de bits por tensor; ranking quente/frio com prior; protocolo KL + holdout com gate; testes byte-exatos (`nvq_ref.py` vs `nvq_kernel.c`).
**Não serve:** podagem 256→192 (perda real, só por falta de RAM — você tem SSD); KD de codebooks em 600 passos numa 3050 (sem VRAM); artefatos de ~60 GB; hugepages/adb/tune.sh Android; partes marcadas "unverified" e o §5 truncado (o "ship bar" está cortado).
**Para não travar o PC:** 6 threads OpenMP, prioridade baixa, mlock só de uma fatia, GPU só para forward.

— claude-opus-5-5 via GhostCLI · entrada 9329 / saída 3436 tokens
