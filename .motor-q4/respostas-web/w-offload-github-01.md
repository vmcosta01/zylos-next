<!-- modelo: claude-opus-5-5 -->
## 1) Técnicas e números que aparecem no material

- **`moecache`** (1º item do JSON; cache de experts): MoE 64 experts/top‑6, cache GPU com 20 experts, 5 traces. LRU = 79,6% de hit → moecache = **85,3% (+5,8 pts)**; stall PCIe por token **1,30 → 0,94 ms (−28,2%)** com a mesma memória. LFU puro piora que LRU (67,2%). Ganho se mantém de 12 a 32 experts de cache.
- **georgemoncure/moe-expert-cache** (trace real de OLMoE‑1B‑7B, 20.480 requisições, 5 prompts, expert 14 MB bf16, NVMe 5,6 GB/s): **LRU = 0,0% de hit em todo cache abaixo de 128 slots** (thrashing de scan cíclico); LFU 17,0%, segmented 10,3%, random 6,7%, Belady 40,2% (cache 64). Os 128 slots mais quentes servem 31,2% das requisições; tokens consecutivos compartilham 41,8% dos experts.
- **Ugine27/Async-MoE-Offloader**: RAM *pinned* como "estacionamento" + **pool estático de slots pré-alocado na VRAM** + LRU + streams assíncronas com `wait_stream` + troca de ponteiros zero‑copy (elimina `empty_cache()`); watchdog de VRAM/RAM; "testado até 4 GB de VRAM". **Não traz tok/s medido.**
- **szibis/mlx-flash** (M3 Max 36 GB): Qwen3‑30B‑A3B 18 GB — **3 tok/s (swap) → 82 tok/s**; Qwen1.5‑MoE 14B — 95 → 122; Qwen3‑8B denso — 51 → 53 (ele mesmo admite ganho marginal). Predição de experts com **97% de acerto**; lê pressão de memória a cada inferência e libera prefetch conforme a folga; proxy Rust com session affinity mantendo KV quente.
- **1architect/macqwen-releases** (M4 16 GB): pool de 6 GB de experts lido in situ pelos kernels: **3,79–3,93 tok/s, +11,3% sobre pool‑off (two‑SE 1,9%)**; keep‑warm ligado 2,55 vs 2,19 tok/s; ~350 MB/token. **Router/MoE gates em BF16 com pesos 4‑bit grupo 32.** MTP de 4B desativado em produção.- **vmelnic/quantum-llm** (RTX 3090 24 GB): **Qwen4‑35B‑A3B** no Strata 0.1.73 `q4_lite` → 8.333 MiB de GPU; 9,30× vs llama.cpp v0.5.0 (6,74 tok/s) com MTP‑4 — o próprio README avisa que os formatos de peso/KV diferem.
- **udokmeci/localllm**: GGUF `UD-Q4_K_XL` do Qwen4‑35B‑A3B = **33,7 GiB**; draft MTP Q8_0 = 1,9 GiB compartilhado entre quants.- **SNU-RTOS/Flash-SLiM**: CMT offline (acesso por chunk em PREFILL/DECODE) + plano de prefetch + double buffering + `io_uring`/`parallel pread` + eBPF.
- **brandonkeung/hpml-longctx-optim**: poda de KV por norma L2 (`KEEP_RATIO 0.7`) + NF4/INT8 até 32k tokens (o trecho só traz configuração, não resultado).
## 2) O que funciona de verdade (e o que falhou)

Funciona: pool fixo + pinned + overlap assíncrono (Async‑MoE‑Offloader; +11,3% do macqwen); **frequência > recência quando o cache é menor que o ciclo** (moe-expert-cache); pressão de memória adaptativa (mlx-flash). Falhou: LRU puro (0%); cache *segmented* pin+LRU (10,3% vs 17,0% do LFU — "parecia obviously correct e não era"); LFU puro acima do ciclo (46,3% vs 53,8% do LRU em cache 256); 262k posições em F16 = 2.278,082 s (capacidade passa, latência falha — quantum-llm); TTFT de 203 s em 131k; `--include` do huggingface pula arquivos em silêncio (localllm).

## 3) O que o zylos deve copiar/combinar

1. **Política híbrida de experts**: LFU (frequência) + recência + **prefetch pelo lookahead do roteador** — o roteador da camada L resolve antes de L+1 executar (moe-expert-cache). O headroom é explícito: Belady 40,2% vs LFU 17,0%.2. **Slots fixos pré-alocados, zero-copy, plano de prefetch gerado offline** (CMT do Flash‑SLiM) e lido in situ (macqwen) — isso é o que evita fragmentação e travamento no Windows.
3. **Router/gates em BF16 mesmo com experts 4‑bit** (macqwen) — crítico para não destruir o roteamento no ~4 bits.
4. **Backpressure por RAM/VRAM real + watchdog** (mlx-flash + Async‑MoE‑Offloader) para não congelar o PC.
5. **KV barato**: poda L2 com ratio 0,7 e KV quant (hpml; Q4H do quantum-llm) para caber nos 6 GB.
6. **Rascunho especulativo**: draft head pequeno (1,9 GiB no localllm), mas note que o macqwen desativou MTP em produção. Meça com **≥128 tokens**: no macqwen, braços de 32 tokens caem dentro da janela de warm‑up (~40 tokens) e leem alto.
7. **Metodologia**: braços pareados com two‑SE e digest, como macqwen faz; evite números de sessões curtas.

## 4) Hype / não serve para o nosso PC

Os números do mlx-flash são de **memória unificada Apple** (~82 tok/s); não transladam para PCIe. A tabela honesta dele (denso 8B: 51→53) mostra que ganho some quando cabe. `io_uring`/eBPF/LiteRT do Flash‑SLiM é Linux‑first. O 9,30× do quantum-llm compara formatos distintos (ele avisa). 262k em F16 é impossível em 6 GB. E o dado mais duro: o GGUF real de Qwen4‑35B‑A3B tem **33,7 GiB** (localllm) — maior que os 23,7 GB de RAM, portanto **streaming de SSD é obrigatório**, não opcional. Sobre "decompilar binários como tarefa": **nenhum item deste material cobre isso**; o que existe é abrir/reescrever o arquivo do modelo (CMT, formato `.hgn` — que não carrega em llama.cpp, per localllm).

— claude-opus-5-5 via GhostCLI · entrada 13854 / saída 7975 tokens
