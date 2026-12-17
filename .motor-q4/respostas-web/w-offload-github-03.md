<!-- modelo: claude-sonnet-5-5 -->
## 1) Técnicas concretas e números medidos- **Cache de experts "quentes" + leitura de experts do disco sob demanda** (recipe DeepSeek‑V4.1‑Flash, `offload__github.json`): "hot expert slots at first lend" = 906 (2 GPUs) vs 241 (1 GPU, 1 socket); NLL servido 0,7149 vs referência 0,7185 (Δ −0,0037, SE 0,0042) — qualidade preservada. Decode 59,0 / 41,1 / 24,5 tok/s conforme menos recursos; startup após compilação 298–1.032 s.
- **Prefix cache repetido**: 35K tokens, 34.816 reutilizados → 11,2 s no 1º pedido vs **2,0 s** no repetido. Prefill 35K: 3.272 tok/s (2 GPUs) vs 1.066 (1 socket).
- **KTransformers (Arthur1200289/ktransformers)**: DeepSeek‑Coder‑V3 Q4_K_M com **14 GB VRAM + 382 GB DRAM**; prefill 10,31 tok/s (llama.cpp, 2×32 cores) → 255,26 (kernel AMX MoE) → **286,55** usando *seletivamente 6 experts* = **27,79×**; decode 4,51 → 13,69 = 3,03×. Também: DeepseekV2 com 11 GB VRAM; InternLM2.5‑7B 1M de contexto com 24 GB VRAM + 150 GB DRAM, NIAH 92,88% (1M) / 100% (128K).
- **PowerInfer (Tiiny‑AI/PowerInfer)**: localidade de ativação, neurons *hot* na GPU / *cold* na CPU + "adaptive predictors"; média 13,20 tok/s, pico 29,08 (RTX 4090, OPT‑175B), até 11,69× llama.cpp. PowerInfer‑2 (arXiv 2406.06282): TurboSparse‑Mixtral‑47B a 11,68 tok/s, até 22×.
- **Bamboo (SJTU‑IPADS/Bamboo)**: top‑k por neurônio — PPL wikitext‑2 idêntico em 100% (6,484) e 20% (6,484), 6,497 em 12%, 6,524 em 10%. Hibrido i7‑13700(8T)+RTX 2080Ti(11 GB): 33,50 vs 7,64 tok/s = **4,38×**.
- **ds41-flash-hybrid (andreasgru)**: 90 experts na GPU, GPU memory fraction 0.90, prefill chunk 16.384, streaming threshold 1.024, `A1_CACHE/SWAP/BUDGET=2/STAT_S/RING=32/STAGER`, experts GPU‑residentes B12X W4A16, prefill CUTLASS em streaming; decode bs1 ~64,6, bs8 ~200–214 tok/s; JSON 10/10.
- **ktransformers-win-builder**: build Windows via Docker, `-TorchCudaArchList "8.6"` (

⚠️ resposta CORTADA no teto de max_tokens; aumente max_tokens se precisar do resto.

— claude-sonnet-5-5 via GhostCLI · entrada 15072 / saída 3500 tokens
