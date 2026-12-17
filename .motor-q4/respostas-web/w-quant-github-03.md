<!-- modelo: claude-fable-5.2 -->
## (1) Técnicas concretas com números medidos
- **Baseline k-quant (o que você tem que bater):** llama.cpp em LLaMA-3-8B — FP16 PPL 6,233; Q4_K_M 6,407 (KL 0,0313); Q4_K_M **com imatrix** KL 0,0282; Q4_0 6,700 (KL 0,0719) (`rahul-j0shi/fp4-int4-quantization-cost`). Em SmolLM-135M/wikitext-2: Q4_K_M ~4,5 bits PPL ~20 (+9%); **Q2_K ~2,6 bits PPL ~23 (+23%)** (`orkait/orka.py`).
- **Calibração bem escolhida > algoritmo exótico:** AutoRound ≥4 bits recomenda 75% UltraChat + 25% OpenCode, `nsamples=128` (96+32). QAD em Qwen3-8B W2A16G64: MATH-500 25,00% → 52,13% com Pile-10k; **86,10% MATH-500 / 75,31% HumanEval+** com calibração code/math (`intel/auto-round`).
- **RRQ** (arXiv 2608.04048): um único checkpoint serve 2/4/6/8 bits e precisão mista por camada, escolhida no load — **experimental, sem deploy em produção** (`intel/auto-round`).
- **VQ + Hadamard:** HadaQuant usa Hessians + Hadamard por blocos 128×128 + QAT (ms-swift/DeepSpeed) em Qwen3-1.7B: 2-bit médio 58,43 vs fp16 68,42 — mas HumanEval 42,20 vs 71,20 e MATH 70,36 vs 83,70; BitNet 2B4T 48,32. Kernels para SM 80/**86**/89/90.
- **Edição nativa em 4 bits:** editar float e arredondar para E2M1 perde 60–70% da edição (>99,9% falha G-QUANT); andar direto nos códigos da grade dá **99,82% de sobrevida vs 36,9% naive**, mantendo >97% dos pesos bit-idênticos (`0xSero/obliterate-model`).
- **MoE em RAM+VRAM:** xiaotu-moe faz decode híbrido GPU/NUMA "1+1=2", variantes de ISA (scalar/avx2/avx512_vnni/avx512_bf16) com loader dinâmico, e validação numérica: MXFP4 erro relativo máx ~3,4e-4, NVFP4 ~8,7e-6, contra ~22% de cauda do motor proprietário; saída byte-idêntica.
- **Formato do container importa tanto quanto o formato numérico:** gpt-oss-20b (12,8 GiB MXFP4) num Ryzen 5 7600X — MXFP4 55,0 GB/s (250 ms em 6 threads) vs NVFP4 12,6 GB/s (1090 ms) e i4 20,9 GB/s (`fior512/Quantization`).
- **Banda, não computação, manda:** DGX Spark — 4 bits > 8 bits; **speculative decoding com draft casado: +81% single-stream**; vLLM 74,8 vs Ollama 59,2 (qwen3-coder-next), 60,7 vs 42,1 (GPT-OSS-120B), mas **Ollama 85,2 vs vLLM 77,1 no Qwen3-30B-A3B** (`sergioamsilva/dgx-spark-field-notes`).
## (2) O que funciona / o que falhou
Funciona: imatrix, calibração mista, k-quants maduros (orka adota que "Q2_K ganha em modelos pequenos"), draft casado + spec decode, A/B numérico contra golden numpy. Falha: orka planar+QAT a 2 bits (PPL ~42, +79%); edição round-to-nearest em 4 bits; THP `always` no xiaotu-moe inflando residente ~5,5× (pico de 554–657 GB) — corrigido com `madvise`; AutoRound avisa que a otimização de MoE (>3× mais rápida, menos RAM) "pode introduzir regressões"; prefill concorrente no Spark: +1% agregado e 5–8× pior latência. **Nesta fatia não há comentários de r/LocalLLaMA ou HN** — só repositórios; qualquer "opinião de usuário" viria só de READMEs.

## (3) O que o zylos deve copiar/combinar
1. **Mire 4–4,5 bits com imatrix/Hessian, não 2 bits.** 56,8 B × ~4 bits ≈ 28 GB (aritmética sua, não fonte) — acima dos 23,7 GB de RAM; o que salva é MoE (~3 B ativos) + streaming do NVMe.2. **Combine Hadamard-128 (HadaQuant) + arredondamento com imatrix (llama.cpp) + receita de calibração 96/32 (AutoRound)** — é a combinação barata e portátil; Hadamard roda bem em Ampere (`latrixlabs/flash-hadamard`).
3. **Formato único multi-bits estilo RRQ** (2/4/6/8 selecionável no load) — casa perfeitamente com sua ideia de "reescrever o arquivo": o roteador escolhe o orçamento de bits.
4. **Decompilador = layout spec + harness numérico:** copie o par `orka verify` (PPL/KL; orka usa `--target 0.05` como orçamento KL) + A/B max-relative-error do xiaotu-moe, e edição *grid-aware* (0xSero) para qualquer reescrita in-place.
5. **I/O sequencial e páginas cheias:** lição madvise (xiaotu-moe) → nunca escrever com stride sobre mmap de pesos; leia shards inteiros.
6. **Roteador e draft:** spec decode só com draft casado (+81%, DGX Spark); e não otimize só single-stream — reporte TTFT / single-stream / aggregate / prefill separados.

## (4) Hype / não serve no seu PC

- Números de B200/GB200/DGX Spark (273 GB/s, 121 GiB, 351 tok/s, checkpoints de 476 GB) — intransferíveis para 6 GB de VRAM.
- Flash-hadamard mede só A100/H100/B200/GB200/5090; **nada mede uma RTX 3050 (Ampere)**.
- QAT distribuído com DeepSpeed + flash-attn (HadaQuant) e abliteration: inviável/fora do objetivo.
- "vLLM sempre vence" cai por terra no caso mais próximo do seu (Qwen3-30B-A3B).
- 2 bits/BitNet: qualidade muito abaixo (48,32–58,43 de médio).

— claude-fable-5.2 via GhostCLI · entrada 14198 / saída 6460 tokens
