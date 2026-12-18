<!-- modelo: claude-opus-5-5 -->
# 1) Técnicas concretas + números medidos
**PowerInfer (SJTU-IPADS/PowerInfer, README)** — localidade de ativação (distribuição power-law): neurônios "hot" pré-carregados na GPU, "cold" calculados na CPU; preditores adaptativos + operadores esparsos cientes do neurônio. Média **13,20 tok/s**, pico **29,08 tok/s** (incl. OPT-175B) numa RTX 4090, **18% abaixo de uma A100**, até **11,69× o llama.cpp**. Roda em x86-64 AVX2 com/sem NVIDIA, **Windows testado**. Modelos: Falcon-40B, Llama2. Pesos do llama.cpp funcionam mas "no performance gain".
**Turbo Sparse (arXiv 2406.05955)** — ~90% de esparsidade em Mistral/Mixtral mantendo desempenho, por US$0,1M; TurboSparse-Mixtral ativa só **4B** parâmetros. ProSparse Llama2-7B/13B: ~90% esparsidade, desempenho igual ao original. **PowerInfer-2 (arXiv 2406.06282)**: **11,68 tok/s** com TurboSparse-Mixtral-47B, até **22×** mais rápido que SOTA.

**NVMe-PowerInfer (amadeobonde/jetson-inference)** — streaming de pesos do NVMe com `io_uring` + double-buffering; preditor de ativação pula ~60% dos neurônios do FFN, cortando I/O em ~60%. Fase 1: **~2,1 GB/s**, GPU ~78%; Fase 2: **~0,9 GB/s**, GPU ~82% (Llama-2-7B-Q4_K_M, Jetson Orin Nano). Config: buffer 512 MB, `io_queue_depth=16`, `sparsity_threshold=0.5`, ctx 512. Q4_K economiza **2× I/O** vs Q8_0.

**Bulut421/activation-sparsity-predictability** — wall-clock end-to-end: **2,20× / 2,71× / 3,19×** em ctx 512/4096/8192 (KV 25→403 MB vs 202→3222 MB). "Time savings compose additively (within 5%); quality costs do not." Preditor learned r512 em OPT-1.3b: **+1,1% ppl** a budget 0.40 com **44%** de compute do FFN poupado, vs **+1151%** da máscara estática.

**smcchargs/CAP-6614-PowerInferMetrics** — harness Windows 11/RTX 8GB: TPM com budget 0 vs 8 GB; usa **7,5 GB** "to prevent OS crashes", `-c 512` para maximizar offload de FFN, sleep de 2 s entre runs, Unified Memory como fallback.

# 2) O que funciona de verdade (e o que falhou)

**Funciona:** sobreposição CPU–GPU. NVMe-PowerInfer: "neuron-level sparsity is most effective when the predictor runs ahead of the GPU — CPU-GPU pipeline overlap is the real win, not the sparsity itself". E Bulut: predição só funciona "only on ReLU-family models, and only with a predictor trained to convergence" (recall 0,940 em 25k tokens vs 0,943 em 250k — plano em N; variou **815×** com o comprimento de treino).
**Falhou:** kernel C++/AVX deu 8,1–9,3× isolado e só **2,4–5,2%** end-to-end ("proved itself unnecessary" — Bulut). Máscara estática (+1151%/+3213% ppl). Magnitude sob penalidade L1 decai (smallest-first 0,011→0,095; largest-first 213→24). Os cinco achados centrais de Bulut **caíram na auditoria**: eram 366 passos de otimizador em vez de 20.520; imitation burden **29,7 → 1,1** ("96% of it was unfinished training"). PowerInfer com pesos **SiLU/SwiGLU "won't benefit from sparsity optimizations"** (cecil-the-coder/powerinfer-strix-halo-rocm). Em Mac (CPU only) "the performance improvement is not significant" (PowerInfer README). CAP-6614 roda **uma vez por modelo**, sem números no material.
# 3) O que o zylos deve copiar

- **Orçamento explícito e separável**: `--vram-budget`, `-t` threads CPU, `-ngl`, `-c` (powerinfer-strix-halo-rocm) — é a interface que permite SSD+RAM+GPU sem thrash. Com 6 GB + Windows, o teto deve ficar **abaixo dos 7,5 GB** usados no CAP-6614, com cooldown e fallback de Unified Memory.
- **Três planos combináveis** (pesos no SSD à la NVMe-PowerInfer; KV esparsa; FFN esparsa): Bulut mede que somam em tempo (até 3,19×) mas os custos de qualidade não somam — meça cada plano isolado antes de combiná-los.
- **Co-adaptar os experts para ReLU/born-ReLU antes de apostar em esparsidade**: a 20% de budget, SiLU custa **+64,8%** ppl, ReLUfied **+0,8%**, born-ReLU **−0,0%**; zero rates naturais ~0%/67%/96% (Bulut). Um MoE SiLU/SwiGLU não ganha nada de hot/cold sem isso.
- **Preditor pequeno e treinado a convergência**: born-eye tem 49.280 params vs 4.730.880 e ganha OOD (+17,4% vs +25,8%), mas perde in-domain e a comparação paramétrica "has not been run" (Bulut).
- **Disciplina de medição**: harness tipo CAP-6614, mas com auditoria estilo `AUDIT.md`/`METHODOLOGY.md` de Bulut (n>1, steps registrados).
- **Lacuna**: o material coletado **não cobre** roteador, rascunho especulativo nem decompilador. Não há números para esses três itens — pedir parte 6.

# 4) Hype / não serve para o PC de vocês- 13,20/29,08 tok/s e 11,69× são em **RTX 4090 24 GB com Falcon(ReLU)-40B FP16** — não transponha para 6 GB.
- **ROCm/Strix Halo (gfx1150/1151)**: hardware errado (AMD).
- **Tiiny AI Pocket Lab, 20 tok/s em GPT-OSS-120B int4** (CES 2026): outro dispositivo.
- **`io_uring` é Linux**; em Windows 11 seria port de I/O assíncrono, e os 2,1 GB/s são do Orin — não copie o número.
- **Otimização de kernel/SIMD** é o caminho de menor retorno (Bulut: 2,4–5,2%).
- **"~90% de esparsidade" Turbo Sparse/ProSparse**: só comprovada em Llama/Mistral com retraining; não há evidência no material de esparsificar um Qwen-MoE.

— claude-opus-5-5 via GhostCLI · entrada 7773 / saída 6096 tokens
