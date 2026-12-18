<!-- modelo: claude-sonnet-5-5 -->
## 1) Técnicas concretas (com números e fonte)

**InfSSD — wici-ai/inferssd (1186★, Apache-2.0)**: streaming de experts MoE do SSD sobre llama.cpp, com GGUF padrão, API OpenAI e chat no browser; Windows 10/11 (CUDA · Vulkan · ROCm "in progress"). Roda **Qwen4-35B-A3B (35B/3B ativos + 20B de tabela n-gram)** em UD-Q4_K_M = **35,2 GB**, UD-Q8_K_XL = 62,3 GB, BF16 = 111,1 GB; são **2 shards** (o 2º guarda a tabela n-gram — precisa carregar os dois). Q8_0 do mrfakename preserva larguras oficiais: experts roteados ficam MXFP4 nativo, FP8 vira Q8_0.
**Abyss — zephel01/Abyss (85★, MIT; fork de Project Maya/Strata)**: tiers **VRAM → RAM pinada → NVMe**, movidos conforme a conversa. Qwen4-35B-A3B (beta): tabela n-gram **lida do SSD**; com drafter **DFlash 2 (RadixArk)** chega a **374 tok/s em código** (RTX 5090); v1.3.248 japonês não fica mais lento; v1.3.250 usa o próprio bloco **MTP** como drafter (saída idêntica) e ganha em japonês/documentos longos, mas DFlash 2 continua à frente em código UD-Q4_K_XL. Vende GGUF nomeados por perfil de PC (`<GPUGB>G<RAMGB>G`); Ornith-397B IQ2_XXS em 16G/64G = **~9 tok/s**, o 122B ~5× mais rápido.
**MacFlash — Miracleofwinds (12★, MIT)**: llama.cpp + offload de experts no Metal, MTP-3 nativo. Em M4 Pro 24 GB com UD-IQ4_XS (~32 GB em disco): prompt de 26.252 tokens → prefill **357,91 tok/s**, decode **24,58 tok/s**, pico **9,30 GiB**; teste de **257.710 tokens** (256K) a 301,07 tok/s, 14m16s, sem OOM. **Leitura SSD dos módulos MoE: 20,45 GiB (26K) e 64,73 GiB (257K)**. Tabela de autoconfig: 16 GB → 5 camadas residentes + 3.648 MiB de cache (MTP off); 24 GB → 8 camadas + 5.888 MiB (MTP on).

**moe-offload — Jakevin (2★)**: cache **LRU por camada** + prefetch pelo router. Qwen3.8-Flash-Next (125B, 512 experts/camada, top-10), cache = 20% (~7,4 GB): baseline 2,52 tok/s → **9,73 tok/s** com prefetch top-12/máx. 3 por camada; hit **84,3% → 94,7%**; pico 11,6 → **8,9 GiB**. Perfil de 1 token (118 ms): GPU 27%, **syncs Python 41%**, SSD 29%. Previsão de router da camada seguinte: recall@10/@16/@24 = **83,6/94,1/96,7%**.
**moecache — joelvarun (1★)**: pinagem por frequência + buffer de prefetch com preditor de co-ativação M[i,j] ajustado numa passada de contagem; hit **79,6% → 85,3%** e stall PCIe **−28%**. Fetch de um expert em PCIe gen4 ≈ 1 ms.

**bitnet.c — artalis-io (31★)**: pread + LRU de experts, **TurboQuant KV 3-bit (8,9× menos memória por sessão)**, `--kv16`, `--draft`, prompt cache, GGUF parser como módulo isolado. CUDA é alvo arquitetural, **não implementado**.
**Group_25_CA_PROJECT (0★, só simulação)**: preditor training-free (votos temporais + tabela inter-camadas + popularidade) para l+1…l+4; prefetch só quando a economia supera o custo; misses preemptam em **chunks de 16 MB**; evicção pelo expert menos provável nos próximos 4 tokens.**Prismlet (0★)**: 105B FP8 streaming numa iGPU Arc 140V; concordância 0,9267 / **KL médio 0,0474**; podar 32 de 128 experts → 0,7750; **piso de 77,2 s** do SSD.

## 2) O que funciona / falha (limitação honesta)
Nesta parte **só vieram repositórios**: não há posts do r/LocalLLaMA, HN nem arXiv no material, logo tudo abaixo é autodeclarado em README, não relato de usuário.

- Funciona: hierarquia VRAM/RAM/SSD com hit rate alta (moe-offload 94,7%, bitnet.c LRU); drafts nativos MTP/DFlash com **saída idêntica** (Abyss, MacFlash).
- Falha: **thrashing** — Mac mini M4 16 GB abortou o cache de 8 GB (moe-offload); no teste de 256K a geração terminou em **8 passos e não devolveu os 3 marcadores** pedidos (MacFlash); syncs de framework comem **41%** do tempo (moe-offload); Nemotron Bolt precisou de `-ub 31` por falta de kernel (moe-offload).
## 3) O que o zylos deve copiar/combinar
- **Orçamento real**: 35,2 GB (UD-Q4_K_M) contra ~29,7 GB somando RAM+VRAM ⇒ **SSD é obrigatório**. Copie os tiers do Abyss e a leitura da tabela n-gram **do SSD** — é o que diferencia de quem faz mmap ingênuo.
- **Cache por camada proporcional** (moe-offload) + **co-ativação** (moecache) + prefetch de 1 camada à frente com o router, cap de ~3 experts/camada (números de moe-offload). É a combinação com maior ganho medido.
- **Rust puro, zero sync por camada**: o gargalo de 41% do moe-offload é Python; um runner C++/Rust "bit-exact" é exatamente o seu caminho.
- **Draft**: MTP nativo (MacFlash) e o próprio bloco MTP (Abyss v1.3.250) — mais simples que manter um 2º modelo.
- **"Decompilador"**: parser GGUF → anatomia do modelo → pesos separados (bitnet.c) + conversor NVFP4→GGUF (Abyss v1.3.249) + LUT FP8→BF16 por expert (Prismlet). *Nada neste material trata de decompilar binários.*
- Instrumente como MacFlash: `bench`, `calibrate`, perfil de GiB lidos do SSD.

## 4) Hype / não serve para o PC
- **MiniMax-M4** (MSA2/MFlashKV, 2,74T, Ascend 950DT): inatingível aqui.
- **Abyss 374 tok/s** é em RTX 5090; o badge de Windows é "lightgrey", não testado.
- **Prismlet** (piso de 77,2 s, "minutos, não milissegundos") não serve para decode interativo; a lição útil é só a métrica de KL.
- **Group_25_CA_PROJECT**: tudo em LLMSimulator, sem hardware.
- **bitnet.c**: sem CUDA implementado — seu ganho real seria o KV de 3 bits e o LRU, não o motor.
- **Pruning de experts** (Prismlet 0,7750) e calibração fora de domínio (0,9683 → **0,6508**) é risco, não feature.

— claude-sonnet-5-5 via GhostCLI · entrada 16311 / saída 6884 tokens
