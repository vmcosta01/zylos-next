<!-- modelo: claude-opus-5-5 -->
## 1) Técnicas e números medidos

- **DFlash (block diffusion)** — drafter ~1B propõe 16 tokens num passe, o alvo verifica num passe, aceita o prefixo correto (lossless) [bstnxbt/dflash-mlx, M5 Max]: Qwen3.5-4B/1024: 53,80 → 182,87 tok/s (**3,40×, aceitação 86,43%**); Qwen3.5-9B: 30,95 → 135,34 (4,37×, 89,55%); Qwen3.5-27B-4bit: 33,55 → 79,02 (2,37×, 90,04%).
- **DSpark em M4 Pro** [trecho truncado do material]: Qwen3.8-27B 4-bit + DFlash 2 → 4,23× math / 3,80× code / 2,72× chat, ~42–65 tok/s; Muse-Glimmer-30B 8-bit → 3,27× math, ~18–26 tok/s; Inkling-2-Mini (MoE loopado, NVFP4) → 27,5 → 72,2 tok/s (2,63×).
- **DDTree (rascunho em árvore)** [humanrouter/ddtree-mlx, M3 Ultra, Qwen3.5 27B 4-bit, code 8K]: AR 27,9 → DFlash 38,6 (1,38×, 85%) → **42,3 tok/s (1,52×, 4,2 tok/ciclo)**.
- **AngelSpec** [Tencent]: 7 arquiteturas (DFly2, DFly, DFlash, DFlare, Eagle3, DSpark, MTP) num pipeline; MTP com TTT até 256k via Ulysses; **DFly2 reusa o KV esparso e os índices top-k do alvo → custo de rascunho constante em qualquer contexto**; avaliação online de comprimento aceito por posição durante o treino.
- **Cache em camadas**: prefix cache L1+L2 em RAM (KV + estado recorrente + hidden + últimos logits) **com spill em SSD, orçamento de bytes/entrada e evicção** [bstnxbt/dflash-mlx].
- **Profundidade por batch**: `num_speculative_tokens_per_batch_size` + n-gram/PLE com `disk_offload` + lm_head FP8 [AEON-7/vllm-ultimate-dgx-spark]: single-stream 46,39 → **115,35 tok/s (2,49×)**; 4 conc. 1,34×; 8 conc. 1,42×.
- **MTP vs DFlash2** [MiaAI-Lab/Qwen3.8-27B-DFlash2-EXL3]: MTP dentro do checkpoint = melhor contexto por GB (~50% mais contexto em GPU pequena); DFlash2 dedicado = ~15% mais rápido. KV ~4,5 bits: NVFP4 em Ada+, **Hadamard-4 em Ampere**.- **Reescrever pesos**: abliteration medida [AEON-7/Qwen3.6-27B-…]: recusas 0/100, **KL vs base 0,000492**, compressão 49% (51 GB → 26 GB).

## 2) O que funciona de verdade — e o que falhou

- Aceitação alta em código/matemática, baixíssima em prosa: 85%+ em código vs **5–10% em prosa criativa, onde a árvore rende ~0%** [ddtree-mlx].
- **Ampere não compila os kernels NVFP4/FP8 de KV** ("Ampere (3090, sm_86) cannot compile those Triton kernels") [MiaAI].
- Concorrência não é ganho em batch-1: 8 pedidos no DGX Spark rodaram sequenciais, ~16,7 tok/s agregado [MiaAI].
- Falhas relatadas: suporte Qwen3.5 "funcional mas incompleto", rollback por camada fraco, aceitação pior em gerações longas [Aryagm/dflash-mlx]; `CPU_CACHE_GB` "aceito mas ainda não ativo" [MiaAI]; reasoning sempre ligado e `max_tokens` apertado devolve `content` vazio [MiaAI]; primeiro start **~15 min** (carga do NVMe + JIT FlashInfer + captura de CUDA) [MiaAI-Laguna].
- *Este bloco (parte 4/6) só contém GitHub: não há r/LocalLLaMA, HN nem arXiv, logo a evidência de uso real vem das notas de limitação dos próprios repos.*

## 3) O que o zylos deve copiar/combinar

1. **MTP embutido no checkpoint como padrão** + um DFlash2 minúsculo como modo "turbo": é o que cabe em 6 GB de VRAM (MiaAI).
2. **Hadamard-4 para o KV**, não NVFP4 — a 3050 Laptop é Ampere.
3. **Cache RAM→SSD com orçamento de bytes e evicção** (dflash-mlx) é literalmente o "SSD+RAM+GPU sem travar".
4. **Roteador de decisão**: acceptance online (AngelSpec) escolhendo profundidade de rascunho (AEON) e **árvore só quando aceitação é alta** (DDTree).
5. **Prefill esparso só por blocos**: seleção token-a-token "shreds local structure and collapses draft acceptance" [bstnxbt].
6. **"Decompilador"**: o único precedente medido de reescrever o modelo é a abliteration (KL 0,000492 / 49%); para formato/binário o material aponta fork do engine (fork exllamav3 da MiaAI). Não há dado algum sobre decompilar binário — não citar número.

## 4) Hype / fora do nosso PC

- Containers AEON/Laguna: arm64 `sm_121a`; "**on an x86/amd64 host it will not start**" e NVFP4 exige Blackwell → aproveitamento zero.
- Supostos de 128 GB unificados, 150 GB de cache, util 0,85: a própria AEON avisa que estourar a reserva causa page-thrash, loops e crash em vez de OOM — crítico com 23,7 GB.
- Todos os números MLX (M4 Pro/M5 Max/M3 Ultra) valem só como referência de design.
- "Supreme Being of the Digital Cosmos", "72h com centenas de agentes", variantes Multimodal/MTP-XS: retórica sem benchmark além de recusas 0/100 e KL.

— claude-opus-5-5 via GhostCLI · entrada 15157 / saída 6552 tokens
