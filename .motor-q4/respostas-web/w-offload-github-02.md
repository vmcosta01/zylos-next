<!-- modelo: claude-fable-5.2 -->
## 1) Técnicas concretas e números

- **Regra dominante: GFLOPS ÷ GB/s.** CPU 7430U = 114/41 = **2,8 FLOP/byte → compute-bound**; Arc B50 = 15000/224 = **67 → memory-bound**. "Todas as técnicas são tentativas de ocupar o que está ocioso" (repo chinês de notas, `03-parallelism.md`/três conclusões). O próprio autor avisa: são **estimativas**, llama.cpp real dá 60–80% do teórico, e "nada disso foi executado".
- **Rascunho/MTP:** só ajuda na parte memory-bound; em compute-bound é pior por 1/α. **CPU 1,3–1,5×, GPU 3–5×**. Tokens aceitos = α(1−α^K)/(1−α), não K×α: com α=0,7 o teto é **2,3 tokens**, logo **K ótimo 4–11, não 32–64** (mesmo doc).
- **Pipeline por camadas não acelera um chat** (latência = soma, não máximo); só paralelismo **tensorial** usa os dois devices — e ele "não existe" no llama.cpp (mesmo doc).
- **KTransformers:** experts roteados na CPU (MXFP4 via kt-kernel), atenção/prefill/experts mais quentes na GPU; tabelas engrama ~200 GB lidas do checkpoint **sem cópia extraída**; prefix cache em host; até 1M de contexto (`05yuki/deepseek-v4.1-flash-1017-ktransformers`). Também: **CPU-GPU Expert Scheduling** (ktransformers, 22/jan/2026).- **mmap + lazy loading:** llama.cpp acessa linhas sob demanda de uma tabela de **103 GiB**; **mediana 15,98 tok/s** em 5 registros (`nha6ki/evo-x5-local-llm`).
- **KTransformers ≈ 2× llama.cpp** com ≥1 GPU 16 GB+ e mínimo 64 GB RAM; **CPU-only → fique no llama.cpp** (`ubergarm/r1-ktransformers-guide`).- **NUMA sem dobrar RAM**, 32 nós balanceados, decode não cai e melhora levemente; `LK_THREADS`; `LK_POWER_SAVING=1` contra throttling térmico; prefill **+10%** (`guqiong96/lktransformers`).
- **Quant:** Q4_0 (saída Q6_K) → KLD **0,032**, **5,97 tok/s** decode, **57,5 pp512**, vs. Q4_K_M cujo repack dá **6–13,5%** de erro de matmul; um `M[QLEN]` mal inicializado causava KLD **0,286 → 0,0667** (`spacemit-k3-llm-inference-notes`).
## 2) O que funciona / o que falhou (relatos de usuários)

**Funciona:** mmap em hardware modesto — **i5-9600K + 64 GB + RTX 2070 8 GB com GGUF IQ2_XXS** foi medido (05yuki); 3090Ti+96 GB DDR5 fazendo paging de NVMe → "**over 3 tok/sec**" (ubergarm); KV cache no host (`memory_gpu_only: false`, lktransformers).

**Falhou:**- **RAID0 de 4 NVMe Gen5: nenhuma vantagem** — gargalo é page cache buffered, não `O_DIRECT` (ubergarm).
- KTransformers "rough around the edges, **not production ready**" (ubergarm).
- **Um modelo por vez em 8 GB:** gerador 7B + servidor de embeddings **travou a placa** (thrashing, sem swap); a thread do runtime vendor derrubou o gerador em **77%** (`spacemit-k3`). Este é o alerta mais direto contra "SSD+RAM+GPU juntos".
- **Boost/turbo:** saídas corrompidas aleatoriamente (KLD médio **124**); no clock nominal, **60/60 runs** idênticos (`spacemit-k3`).
- `llama-server --embedding`: **7,3 GB** em `-c 4096`, **OOM em `-c 8192`** (`spacemit-k3`).- **Longas:** 425 s e 976 s (≈537 s de geração); 4 slots só com respostas curtas (`nha6ki`).
- `cache_lens = max_new_tokens + 2048` e múltiplos de 1024, senão erro em sessões longas (lktransformers).
- `ktrun`: padrão `--cpu_infer 380`, **384 GB+ RAM**, GPU 16 GB+ — perfil oposto ao nosso.

## 3) O que o zylos copia/combinar1. **A partição MoE já medida:** atenção + KV + parte densa na RTX 3050 6 GB; experts roteados em RAM→SSD por mmap (ktransformers + nha6ki). É a única divisão validada em MoE real.2. **K de rascunho 4–11**, e expectativa de **1,3–1,5×**, não 3–5×: o doc não mede o i5-13420H, mas pela lógica GFLOPS/GB/s ele é vizinho do caso compute-bound (7430U), não do Arc B50.
3. **Roteador = scheduling de experts**, não um segundo modelo: reaproveite o mesmo escore que decide offload (ktransformers, Expert Scheduling).
4. **Ciclo de qualificação:** "a patch stays only while that holds" contra 24 textos e o erro padrão da referência, com `tools/qualify.sh` em ~15 min (05yuki). Ninguém mais aqui publica isso — é o diferencial para "melhor que todas as existentes".
5. **Dynamic quants (UD-\*)** resistem melhor a bpw baixo que modelos <70B (ubergarm) — favorece ~4 bits em 35B-A3B; e Q4_0/Q6_K quando o backend repaclota (`spacemit-k3`).6. **"Decompilador"** ≈ ler o tensor direto do checkpoint sem cópia extraída (05yuki); reescrever layout é território de SFT do kt-kernel, não de inferência.

## 4) Hype / não serve ao PC
- `Field_Programmable_Inference`: o próprio autor diz "**near-zero value at small-model scale**" e é FPGA (christophermaglio).
- `flash-attention-rtl`: README vazio, **zero números** (codedev0110).- AMX/preload `amx`: só Xeon (txg1550759, lktransformers).
- Cluster de telefones e MTP para Qwen3.8: **não existem / não confirmados** (doc anônimo).
- 233 GiB em disco, 512 GB RAM, 1M tokens, EPYC+4090: fora de 23,7 GB / 6 GB VRAM.
- **Nenhum número deste material foi medido num PC com 6 GB de VRAM e 23,7 GB de RAM** — todo benchmark vem de outra máquina.

— claude-fable-5.2 via GhostCLI · entrada 17341 / saída 6359 tokens
