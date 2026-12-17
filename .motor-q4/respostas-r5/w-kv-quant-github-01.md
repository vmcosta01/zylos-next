<!-- modelo: claude-sonnet-5-5 -->
## 1) Técnicas concretas e números (só do material)

- **OASISKV (fragmento inicial do JSON, README de integrações)**: padrão de qualidade = host‑KV `int8` + Quest `int8` (`alpha=0.25`) — "matched uncompressed BF16 runner‑up logit margins" na ablação H100, **reduzindo à metade** a RAM host e o tráfego PCIe. Preset llama.cpp: `--oasiskv-index quest --oasiskv-alpha 0.25 --oasiskv-kv-quant int8 --oasiskv-cap 8`; caches RAM/NVMe `OKVS1`/`OKVP1`. Quando o gargalo é RAM/NVMe/VRAM do índice: `wht_int4` + `SphereIndex` (`beta=0.10`) → **host KV 1.97× menor, índice GPU 3.82× menor**. Há QSA nativo para `Qwen4-35B-A3B` + `NEXTN` MTP no SGLang e prefill esparso frio.
- **SpectralQuant (Dynamis‑Labs/spectralquant)**: sinal concentrado em **3–4% da dimensão do head** em 6 modelos/4 famílias; calibração de **15 s**. Cos 0.9485 vs 0.9226 do TurboQuant (Qwen2.5‑14B); compressão 5.95× vs 5.02×; **0.257 ms/step vs 0.566** (512 tok); PPL 7.51 = 7.51 (Qwen7B/1024). Wilcoxon p=0.031 (10 seeds, 1.5B). **K: d_eff≈4; V: d_eff≈40–55** → tratar K e V de forma assimétrica.
- **OScaR (ZunhaiSu/OScaR‑KV‑Quant, arXiv 2605.19660)**: Token Norm Imbalance como gargalo; só rotação canalizada + escala omni‑token, **data‑free e sem calibração**; INT2 quase lossless em LongBench‑E (Llama‑3.1‑8B, Qwen3‑8B), superando KIVI/OTT/QuaRot/TurboQuant+; **3.0× decodificação, 5.3× menos memória, 4.1× throughput** vs BF16 FlashDecoding‑v2.- **trellis‑kv (kacper‑daftcode)**: **4.09 bits/elemento, 16.5 KiB/token** (vs 20.0 int4+Hadamard, 26.25 int4K+E4M3V, 64 bf16); erro menor que uniform 5‑bit; encoder **5.8 M vetores/s** (5090), decoder = *lookup* de tabela de 12 bits. Sweep: 0.090/0.0775/0.0714/0.0679/0.0667 (L=8/10/12/14/16) vs 0.0808 int4+Hadamard; Lloyd em 4 M linhas reais leva L=12 de 0.0710 → **0.0675 em 175 iterações**.
- **mini‑infer (psmarter)**: 55.7→219.1 tok/s (3.9×, 1→8 clientes, 4090); PagedAttention = **100% do baseline HF** (406 tok/s, bs=8); chunked prefill **−57–67%** de pico ITL; prefix cache **TTFT −22%**; CUDA graph **−28.9%** (1.5B bs=1); Flash Decoding 3.31× (seq 4096).
- **nishantsharma198/kv‑cache‑quantization**: KIVI dá **erro de attention‑score 28.5% menor** que per‑token‑only a 2 bits; **pré‑RoPE < pós‑RoPE** (2–4 bits); k‑means não‑uniforme **−60% MSE** vs uniforme; pipeline estilo KVQuant **73–75% menos MSE** que KIVI em tensor sintético.## 2) O que está de pé e o que falhou

- **Verificado**: llama.cpp + CUDA (Linux) e Metal (macOS), 6.204/6.204 testes (OASISKV). No macOS, QSA e `OKQ1` só em **emulador MSL de CPU** (20/20 testes), bare‑metal pendente.
- **Nosso risco**: "Windows + NVIDIA CUDA (MSVC)" é **"Experimental", sem CI e sem benchmark** — e SGLang/vLLM "not supported" no Windows (OASISKV).
- **Falhou / fora do caminho**: no mini‑infer, spec‑decoding (aceitação 55.85%) e CUDA graph estão em "benchmark independente, **não接入 no serving default**"; TP=2 deu **zero ganho** (comms > cálculo), só correção idêntica.
- **Falhou e foi consertado**: trellis‑kv com codebook aleatório em L=12 **reprovou** o gate a 32K (top‑1 −0.08 pt [−0.15, −0.01]); só o Lloyd treinado passou.
- **Honestidade**: o repo nishantsharma198 declara tudo NumPy/CPU, **sem modelo real**. E nesta parte (2/2) **não há** posts de r/LocalLLaMA nem HN — não posso afirmar o que "usuários" relatam.

## 3) O que o zylos deve copiar/combinar

1. **`wht_int4` + SphereIndex** (OASISKV) — é o preset que declara exatamente nosso alvo ("host RAM/NVMe/VRAM é gargalo").
2. **Assimetria K/V + rotação Hadamard barata por camada**: d_eff 4 vs 40–55 (SpectralQuant) e TNI (OScaR) justificam custo quase nulo; é a alavanca de maior retorno para chegar a ~4 bits.
3. **Codebook treinado (Lloyd) offline**, não aleatório (trellis‑kv) — cabe no NVMe e o ganho é medido.4. **Decoder = tabela (trellis‑kv) / BitDecoding (OScaR)**: encoder Viterbi não roda em GPU de laptop; decodificador de lookup sim.
5. **Índice esparso (Quest, `alpha=0.25`) + cap de working set**: OASISKV só eleva a 4096 tokens em full‑attention 32+ camadas; com MoE de ~3 B ativos, começar bem menor.
6. **Esqueleto de engine**: paged KV + prefix cache (−22% TTFT) + chunked prefill (−57–67% ITL) + draft pequeno (mini‑infer 0.5B→7B, 55.85%) = base do rascunho especulativo; o **roteador** passa a ser o módulo que liga/desliga spec, esparsidade e offload.
7. **Decompilador**: nada no material cobre isso; copiar só o padrão "calibrar 15 s uma vez, medir" (SpectralQuant).## 4) Hype / não serve no nosso PC

- TP, PD‑disaggregation (12.3/14.7/519 ms), 8 clientes, SGLang/vLLM: exigem servidores/multi‑GPU — fora de 6 GB + Windows.
- Números de RAM/PCIe do OASISKV vêm de **ablação H100**; PCIe ≠ NVMe do i5‑13420H.
- OScaR INT2: números são de LongBench‑E em 8B com kernels de Tensor Cores, e a integração vLLM/SGLang está "under active development".
- trellis‑kv: medido em **RTX 5090** e num modelo 27B; 16.5 KiB/token não transfere direto ao MoE.
- Títulos tipo "3% Is All You Need"/"Occam's Razor" e p=0.031 com 10 seeds: usar como indício, não como promessa.

— claude-sonnet-5-5 via GhostCLI · entrada 10527 / saída 6555 tokens
