<!-- modelo: claude-opus-5-5 -->
## Aviso de escopo
O lote é só **títulos HN (título+URL+pontos+data)**. Não há comentários de usuário, nenhum KLD, nenhum PPL, nenhum benchmark de qualidade. Isso limita as seções (2) e (4).

## (1) Técnicas que aparecem, com números do próprio material
- **Offload de MoE grande em RAM/disco:** `coderredlab/runNburn` (Show HN, 11 pts, 2026-07-30) — "295B MoE de um GGUF de **98GB** em desktop de **64GB RAM**". Nenhum tok/s ou KLD no título.
- **Slotstream** (`carloslfu/slotstream`, **240 pts**, 2026-09-01; repost de 3 pts em 2026-08-31) — "Qwen3.8‑Flash‑Next **4‑bit**, **104GB** em Mac de 48GB, **~12 tok/s**". É o **único número de throughput de offload do lote inteiro**.
- **OpenGraviton** (`opengraviton/graviton` 17 pts; site 13 pts, 2026‑03) — "500B+ params em Mac Mini", sem números.
- **Spec decode:** `SafeAILab/EAGLE` — EAGLE‑3, "**5.6x speedup**" (2 pts, 2025‑04‑06), o único multiplicador do lote. `eagle-hq/EAGLE-4` (2 pts, data 2026‑10‑21) — drafter para vLLM/SGLang.
- **LMSys:** "Production‑Ready Speculative Decoding Models and Framework" (1 pt, 2025‑12‑25); "DFlash and Spec V2" (4+1 pts); `z-lab.ai/projects/dflash` "Block Diffusion for Flash Speculative Decoding" (3+2+2 pts). **Nenhum número** no material.
- **Base teórica:** arXiv 2302.01318 (speculative sampling), 1 pt, duas entradas duplicadas.
- `mscheong01/speculative_decoding.c` (2 pts, 2024‑04‑22) — spec decode em C puro.
- **AlifZetta** (`axz.si`, 4 pts) — "LLMs sem GPU".
- **Servidor DGX Spark** (sem URL, 4 pts) — "**55–90 tok/s** em C4, **sem spec decode**".

## (2) O que funciona na prática (e o que falhou)
- **Não há um único comentário de usuário no material**; qualquer afirmação sobre "funcionou/falhou" seria inventada. O único sinal é engajamento: **slotstream 240 pts ≫ todo o resto (≤17)**. Ou seja: a comunidade validou *offload de MoE em RAM*, não rascunho especulativo.
- Spec decode tem tração fraca: LMSys 1–4 pts, EAGLE 2 pts, speculative_decoding.c 2 pts.
- DFlash tem **3 postagens repetidas** (fev, abr, jun) e o arXiv aparece **duas vezes** — recirculação, não adoção comprovada.
- EAGLE‑4 traz data **2026‑10‑21**, futura/inconsistente com o resto do lote → metadado pouco confiável.
- **Falhas:** nada documentado no lote. Não posso afirmar.

## (3) O que o zylos deve copiar/combinar
Aritmética do seu alvo (derivada do *seu* hardware, não do material): 56,8 B × ~4 bits ≈ **~28 GB de pesos > 23,7 GB RAM + 6 GB VRAM**. Logo caber inteiro é impossível — streaming é obrigatório, não opcional.
1. **Copie o padrão runNburn/slotstream:** GGUF mapeado, janela de *experts quentes* residente em RAM, resto em NVMe com prefetch. É o padrão que a comunidade mais aplaudiu (240 pts) e é o que casa com MoE.
2. **Por que funciona no seu caso:** só ~3 B ativos por token ⇒ o padrão de acesso é **esparso e previsível**, o que permite buscar o expert seguinte em paralelo ao cálculo. Um denso de 4 bits não teria essa folga.
3. **Slots em vez de carregamento total** (ideia do nome/escopo de slotstream): trocar blocos/experts é o que mantém SSD+RAM+GPU sem travar; 12 tok/s do slotstream é a ordem de grandeza de referência em Mac unificado — no i5‑13420H + NVMe espere menos, salvo NVMe rápido.
4. **Roteador: espaço aberto no lote.** Nenhuma fonte descreve roteador. Use‑o para **escolher o drafter** (nunca para escolher quantização, que é o que já está gravado no arquivo).
5. **Rascunho:** o único multiplicador documentado é EAGLE‑3 (5.6x, título). Mas spec decode só paga se o drafter couber **inteiro** em RAM/VRAM sem competir com o streaming de pesos — risco real de você ficar mais lento. DFlash/block‑diffusion é a direção publicada (3 reposts), porém **sem números**: trate como aposta.
6. **`speculative_decoding.c`** vale como especificação mínima do loop (accept/reject) para validar seu Rust, não como performance.
7. **"Decompilador":** nada no lote cobre abrir/reescrever modelo nem decompilar binários. O que dá é que os projetos de offload justamente *remapeiam* o GGUF; reescrita é trabalho seu.

## (4) Hype / não serve para o PC
- **OpenGraviton 500B+ (13–17 pts)** e **AlifZetta "sem GPU" (4 pts)**: demos voltadas a Mac/unificado; sua VRAM é 6 GB.
- **DGX Spark 55–90 tok/s:** hardware de datacenter; e a própria frase diz "no spec decode". Inútil como meta.
- **EAGLE‑4 (vLLM/SGLang):** você não roda esses servidores.- **Spec decode com RAM cheia:** qualquer drafter extra rouba banda do streaming — pode ser negativo.
- **Promessa "melhor que todas as existentes":** o lote não traz **nenhum** KLD/PPL/benchmark de qualidade. Sem medição própria, a alegação é retórica.

— claude-opus-5-5 via GhostCLI · entrada 1742 / saída 4378 tokens
