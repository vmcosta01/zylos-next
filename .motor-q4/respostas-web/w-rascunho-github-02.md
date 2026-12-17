<!-- modelo: claude-sonnet-5-5 -->
## 1) Técnicas com números (fontes do próprio material)

- **intutic/turing** (10★): cache KV int4 = **2,4× tokens** vs 16 bits a **+0,02 nats**; o fp8 cego do vLLM derruba Qwen2.5-1.5B de 57%→2% no GSM8K, e o fp8 calibrado dele mantém **56,6%** (99,0–101,3% da velocidade do vLLM a 16K tokens); decode 4-bit **1,09–1,34× vLLM** numa L4; EAGLE-3 em Qwen3-8B **101,0–102,4%** de vLLM (13/15 células); **MoE 4-bit com kernels Marlin: Qwen1.5-MoE 101–127% de vLLM**; `--moe-expert-slots` calcula alguns experts **na CPU** e cabe Mixtral-8x7B numa GPU de 24 GB; paridade de logits com HF em **16 tipos** e 13 GGUF batendo com llama.cpp.
- **bassrehab/speculative-decoding**: roofline — 7B em FP16 (14 GB) leva ~7 ms só de carga vs ~0,1 ms de cálculo (**98% esperando memória**). Em M1 (GPT-2 124M→774M): greedy **72,8 tok/s (1,10×)** vs AR 58,5; **sampling 49,0 tok/s (0,85×)**; árvore 12,6 tok/s. Fórmulas: α = 1 − D_TV(p,q), K* ≈ −1/ln α → α=0,8 ⇒ **K=4–5**.
- **swiss-ai/apertus-speculative-decoding**: k adaptativo por carga vale **~4% geomean** vs melhor k fixo; k=7 com C=128 desperdiça **~22% do tempo de GPU e 45–46% do trabalho**; TP4 k7 dá **1,44–2,64×** a C1024 mas **−28 a −45% no Arena-Hard** a C128 e **+~70 GiB**; drafter EAGLE e10 adaptado por traces: **+17%** (k3/C1) e **+14%** (sumarização); drafter de 1 camada: economiza **1,35–2,2 ms**/camada mas EAL 3,52 vs 4,63 e **reprovou o gate greedy 2×**; multi-drafter **10–27% mais lento**; n-gram **<0,1%**; top-k5 **−5% a +8%**; KV sparse do drafter **reprovado** nos gates.
- **patrickbdevaney/qwen3-vl-tensorrt-edge-llm**: EAGLE-3 aceita **3,76 tokens por verificação**; **67–78 tok/s** (perfil 128K KV, ~35 GB) e **88–92 tok/s** (perfil 8K KV, ~16 GB); engine base 4,0 GB + draft 763 MB; **cold start de 6–8 s por request**; sem baseline AR medido.
- **Mog9/tri-sds**: SGLang 41,5→95,2 tok/s (B=1) vs tri-sds 30,6→76,1; razões **1,56–2,49×** idênticas mas throughput **~30% menor**; aceitação **0,8–0,95** na mesma família, caindo com batch.
- **MuseThinker/Nexllama**: sweep de dois níveis (none/MTP/DFlash2/EAGLE-3 × profundidade 1/2/3/4/6), 5 passos de 256 tokens, **mediana**, **T=0,8**; KV **q8_0**; MoE mantém **experts mínimos na CPU + cache de experts na GPU**; **gate adaptativo** desliga drafting quando para de pagar.- **z-lab/dflash** (6.318★): block diffusion para rascunho paralelo; há checkpoint para **Qwen3.6-35B-A3B** (nossa classe de alvo); integra SGLang/vLLM/llama.cpp b10658+. Repo truncado do topo do slice: 9× mais dados, **2,15→2,94 tokens/rodada, 1,56×→2,00×**.
## 2) O que funciona de verdade / o que falhou

Funciona: head EAGLE-3 pronto + engine 4-bit; MoE com experts divididos CPU/GPU; **medir em vez de deduzir** (Nexllama); gates de correção reproduzíveis (Apertus).
Falhou: SD em modo sampling (0,85×); árvore em hardware pequeno (12,6 tok/s; Apertus não vê ganho a C≥64); drafter ultra-raso; KV sparse do drafter; multi-drafter; disaggregation P/D; top-k estreito; fp8 não calibrado.
## 3) O que o zylos deve copiar/combinar

1. **MoE 4-bit com experts na CPU + cache de experts na GPU** (turing `--moe-expert-slots` + regra Nexllama + backend llama.cpp que roda "MoE maiores que RAM") — é o único caminho plausível para 56,8 B com 3 B ativos em 6 GB de VRAM.
2. **KV cache por camada**: quantizar só camadas seguras e deixar o resto em precisão cheia (ideia turing, +0,02 nats / 2,4× tokens). Essencial num modelo reescrito pelo "decompilador".
3. **k adaptativo + gate de desligamento** (Apertus ~4% geomean; Nexllama) e **K inicial 4–5** derivado de α.
4. **Suite de paridade**: logits vs HF/llama.cpp (turing) + mediana amostrada a T=0,8 (Nexllama) como prova de que reescrever o binário não degradou — é o que faltou nos projetos que "falharam em silêncio".
5. **Roteador**: hot-swap de drafter sem restart (Apertus) e a métrica de tokens/rodada 2,15→2,94.

## 4) Hype / não serve no PC
- **AEON-7**: exige DGX Spark/Blackwell + vLLM patcheado; **8,9 tok/s por request** já em C=1.- **TensorRT-Edge-LLM/Jetson**: engines amarrados à GPU e à versão do TensorRT; NVFP4/SM 12.1 não existe na 3050. Copiar só a **ideia de dois perfis de KV** (longo vs baixa latência) e o split export/target.
- **mlx-dspark** (4× "lossless"): Apple Silicon.
- **Cuidado real**: cold start de 6–8 s por request (patrickbdevaney) travaria num PC com NVMe.
- **Aviso de tamanho**: o autor do tri-sds diz que num GPU de 4 GB "o modelo é pequeno demais para SD funcionar direito" — rascunho grande demais mata o ganho.
- **Windows**: os wheels do turing são Linux/macOS-arm64; no Windows ele compila do fonte com compilador C++20. Nexllama declara suporte a Windows.

— claude-sonnet-5-5 via GhostCLI · entrada 14473 / saída 7017 tokens
