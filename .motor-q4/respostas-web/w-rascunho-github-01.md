<!-- modelo: claude-fable-5.2 -->
## 1) Técnicas concretas + números (fonte)

- **Self-speculação pela cabeça MTP do próprio alvo** — AMOS144/Vates (Qwen3-Next-80B-A3B 4-bit, K=3, 48 camadas MoE, 10/512 experts + shared); tfriedel/qwen3.6-rtx3090-lab: 35B-A3B em llama.cpp IQ4_XS **numa GPU = 115–133 tok/s, 128K ctx, 96% SM util**; tp2-mtp 225–287 tok/s.
- **Drafter de 1 camada sobre hidden states** — AtomicBot-ai/woodcock: 2.00× (Qwen3-1.7B, 120.5→240.6 tok/s) e 2.23× (4B, 55.6→124.2); math 2.48×/2.88×; tokens/rodada 2.94 e 3.02; 67.5%/68.4% de acordo no 1º token; lossless por construção (igualdade fp32 + chi-square).
- **Cortar o vocabulário do rascunho**: woodcock 151.936→16k tokens: passo do rascunho 1.75→0.61 ms, tokens/rodada 2.09→2.07.
- **SSD streaming com prefetch preditivo + expert-major prefill** — Vates: bundle ~42.7 GiB, perfil medido ~10.96 GiB ativos / ~11.51 GiB pico MLX (explicitamente *não* RSS); IsoQuant K4/V3 + rotações SO(4): 128k ctx de ~3.0→~0.68 GiB de KV.
- **Treino de rascunhistas** — sgl-project/SpecForge (1332★): EAGLE3, P-EAGLE, DFlash, D-PACE/D-PAL; NickL77/BaldEagle: EAGLE2+TTT = **11.7% mais rápido, 8.4% mais aceitação**, mas dados custam 650 GB (ShareGPT 68k) a 2 TB (Ultrachat 200k).
- **shreyansh26/Speculative-Decoding**: 7 métodos sob um contrato comum; MTP 1 camada (1000 steps) 93.75%/96.73%, 2 camadas (1500) 98.83%/98.32% — em 100 prompts com sobreposição de treino, H100.
- **KV 4-bit** — tonyd2wild MiniMax-M3: 36.6 tok/s JSON / 31.8 code, 196K ctx, pool de 208.128 tokens, W4A16 GPTQ 224G→112G/nó, ~9G/nó sobrando para KV (b12x nvfp4 + KVarN k4v2), drafter EAGLE-3 int4 de 1.6 GB; GMU 0.929 é "knife-edge".

## 2) O que funciona; o que falhou

thc1006/qwen3.6-speculative-decoding-rtx3090 é a fonte mais honesta: **drafter externo perde feio e o batching alarga a diferença**; com as camadas do próprio alvo (DFlash + MTP) **vence em janelas curtas e 1 request por vez** — mesma config medida 12× num dia: **+17.3% a +26.7%**, enquanto a referência sem especulação tem CV de 0.42%. Retratações do próprio repo: os "100% de aceitação" eram **artefato de contagem do llama.cpp**; o drafter nunca foi compatível de vocabulário; 3/4 das v1 devolveu thinking truncado; `llama-server`+draft **aborta** em `bcb5eeb64`. Ruído: mesma config 2× no mesmo dia difere **9.4 pp** (A16); A17: comparações thinking-off são confundidas pelo comprimento de saída (chega a inverter um sinal). Abertos upstream: rollback recorrente, ordenação de saída, invalidação de checkpoint híbrido. Falhas Ampere (tfriedel): alinhamento de dimensão do Marlin mata TP=2, PP não implementado; e o truque tp2-mtp **não trans fere** para Qwen3.8.

## 3) O que o zylos deve copiar/combinar

1. **Só self-spec (MTP/DFlash)** com o alvo, nunca drafter externo — é o único regime que venceu no mesmo modelo da família (thc1006); woodcock explica o mecanismo: o forward do alvo custa 2.1× o passo do rascunho (19.8 vs 0.61 ms).
2. **Vocabulário do rascunho reduzido** (~16k) — woodcock; com 6 GB de VRAM cada MB de lm_head do rascunho dói.
3. **Arquitetura Vates**: pré-fill síncrono expert-major e decode assíncrono com prefetch preditivo + `pread` paralelo em C++ — separar as duas políticas de I/O é exatamente o "SSD+RAM+GPU sem travar". Copiar a arquitetura, não o código (MLX/Apple Silicon).
4. **KV 4-bit** (IsoQuant K4/V3; b12x/KVarN) para devolver RAM aos experts.
5. **Treinar o rascunho com saídas do próprio alvo** (80k respostas, woodcock), não ShareGPT/Ultrachat brutos.
6. **Camada sem treino primeiro**: n-gram/suffix (shreyansh26) — análogo do `ngram-mod` a ~130 tok/s com 262K ctx que tfriedel reproduz do post do r/LocalLLaMA; é o candidato realista para a 3050.
7. **Roteador**: haiduo/Jakiro já faz alocação/routing MoE e distribuição de pesos; SpecForge dá o pipeline de treino. Combinar: roteador escolhe experts/lane, MTP escolhe a janela (a regra de woodcock de **escolher o comprimento da cadeia por rodada a partir de latências medidas** casa perfeitamente com RAM/SSD variável).
8. **Protocolo do thc1006**: baseline casado dentro de cada run, mesmo número de tokens forçado, interleaving, e citar **faixa** — não intervalo.

## 4) Hype / não serve no PC

2× DGX Spark (36 tok/s), ~578 tok/s numa 5090, ~200 TPS do DiffusionGemma, TP=2/TP=4 e 470K ctx: hardware inexistente aqui. Treinar EAGLE3 em 2 TB: inviável. "3× Faster" do BaldEagle é manchete sem medição no repo. E nenhum número de 3090/H100/M4 Max/GB10 extrapola para uma RTX 3050 de 6 GB — o próprio Vates alerta que seus GiB não são RSS e exigem headroom, algo crítico com só 23.7 GB de RAM.

— claude-fable-5.2 via GhostCLI · entrada 15112 / saída 5721 tokens
