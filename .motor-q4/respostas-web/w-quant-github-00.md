<!-- modelo: claude-fable-5.2 -->
# Quant — parte 1/5: leitura crítica para o zylos

(Nota: só tenho este lote; o último repo da lista vem truncado, sem conteúdo.)

## 1) Técnicas concretas + números medidos

**Ladder híbrido por tipo de tensor (o mais importante para MoE)**
- `promzeus/gh0stx-glm46-gb10`: MoE 355B‑A32B/160 experts → **expertos IQ2_XXS + resto Q5_K**, 93,8 GiB a **2,26 BPW**; decode **11,45 → 17,14 tok/s** com `draft-mtp` (n‑max 1); contexto 113.664 tok com MTP+KV q4_0; corrige‑se **1200 linhas / 1,63 M tokens** de calibração.- `pritornyi/giga-embeddings-10B-A1.8B_hybrid`: **IQ4_XS/Q5_K** híbrido → 6,17 GiB (vs 10,38 Q8_0, 19,52 BF16); nDCG@10 **0,8440 vs 0,8434** (BF16); **0,043 s/seq vs 0,053** (Q8_0) — híbrido melhor que Q8_0; BF16 que estoura VRAM cai para 0,798 s/seq (spill de RAM).

**Refino pós‑quantização com gate iso‑byte**
- `h1neolzr7f/jumping-forge`: `KQuant-Refine` (codec bit‑exact Q2_K/Q3_K, Ledoit‑Wolf + AdaRound ±1) tocando **120/176** tensors com **0 bytes** de delta. WikiText‑2 (calibração 100% zero‑Wikipedia): KLD médio **0,2002 → 0,1869 (−6,64%)**, P99 1,8285 → 1,6785, Top‑1 80,85% → 81,39%, PPL **8,313 → 8,204** (ref. Q8_0: 7,180±0,208; z=2,17σ, p<0,03). FineWeb‑Edu disjoint (#400+): KLD **0,2570 → 0,2322 (−9,65%)**, PPL 10,666 → 10,293, Top‑1 +1,04pp. `AutoKL-DP` (MCKP/DP): −0,23% tamanho, KLD +3,16% **n.s. (z=+1,04)**, mas Max KLD 14,410 → 12,420.
- `angry-kratos/quantized-llm-bench` (RTX **4050 Laptop 6 GB** — o análogo mais próximo do nosso PC): Q4_K_M **2,8×** decode (186 vs 67 tok/s), **−45% VRAM** (1,9 vs 3,6 GB), +4% PPL; Q5_K_M +0,2% PPL a 2,4×; flash‑attn 5,8k → 11,9k tok/s prefill; `-fa on -ub 512 -np 4` → TTFT p95 338→33 ms (−90%), +23% throughput; **offload parcial colapsa decode (64 → 201 tok/s de ngl 0 → full)**; CUDA +34% prefill sobre Vulkan; guard térmico ≤62 °C. Ladder próprio: XQ3‑boost +1,2% PPL/9% KL vs IQ3_M; energia 859 → 298 mJ/tok.
**Infra de calibração e de pipeline**
- `giovannimanzoni/Imatrix-Calibration-Dataset-Builder`: **55.679.168 tokens**, ≥1500 chunks exigidos, `-c 16384 --save-frequency 50 --output-frequency 10 --parse-special --no-ppl`; bloqueia 3 shards unsafe; alvo citado é um **Qwen 35B‑A3B BF16 GGUF** (nosso caso).
- `pritornyi/...`: pipeline **nativo Windows/PowerShell**, thresholds fixados antes de medir, "exit code não prova nada", **413/413** tipos de tensor relidos do arquivo, cosseno 0,99923672 (limite 0,999), tokenização 21/21 idêntica; patch `llama-giga-taps` despeja **decisões de router por camada**.
- `ajfonthemove/llama.cpp-shared-kv-quant-fix`: tensores presentes mas não usados ⇒ imatrix não os cobre ⇒ `llama-quantize` **morre** ("Missing importance matrix"); correção: Q8_0 para esses (3 arquivos, 165 linhas, teste).
- `nerun/imatrix-gguf-quantizer`: build pinado, retomável (tmp→rename), cabeçalho MTP opcional; custo: **~170 GB disco / 32 GB RAM** para ladder de 24 quants de um 9B.
- `Kaito-ishiguro/offline-translator-ja`: ladder COMET 0.9001 / 0.9022 / 0.9000 / 0.8988 (Q4_K_M −0.0013, dentro do limiar 0.005); "todo o ladder está em ~0,003".
- `JackHe313/...`: imatrix `--chunks 100`, **2,05×** com binding de núcleos; evita `iq*` em DSP.

## 2) O que funciona de verdade (e o que falhou)

Funciona: ladder híbrido (giga), flash‑attn/ub=512 (angry‑kratos), MTP como draft grátis (gh0stx), pipelines com gate e retomada (giga, nerun), calibração de domínio (translator‑ja). Falhou / não generalizou: AutoKL‑DP "prior‑only" sem significância (jumping‑forge), GUI de 2 stars com bugs de encoding corrigidos duas vezes (YoutechA320U), ladder completo fora de orçamento de RAM (nerun).

## 3) O que o zylos deve copiar/combinar
1. **Ladder por papel de tensor**: atenção/router/camadas compartilhadas em Q5_K–IQ4_XS na VRAM; **apenas os experts** em IQ2/IQ3‑XS em RAM+SSD (giga + gh0stx). Justificativa: decode é limitado por banda dos **ativos** (~3 B), e angry‑kratos mostra o custo do offload parcial.
2. **Protocolo iso‑byte + dupla benchmark** (jumping‑forge): gate ≤+0,5% tamanho, KLD vs logits Q8_0, PPL, Top‑1; e **calibração sem vazamento** (zero‑Wikipedia) + held‑out disjoint. É assim que se "supera os demais" com prova, não com hype.
3. **Blindagem de MoE**: enumerar todo tensor, classificar usado/não‑usado e nunca deixar linha de imatrix ausente derrubar o quantizer (lição do shared‑kv‑fix).
4. **Router com instrumentação**: usar o padrão `llama-giga-taps` (dump de decisões de router) + orçamento de aceite explícito tipo "0,005 negligível" (translator‑ja). Router determinístico + LLM para a cauda longa é exatamente a arquitetura de segurança do translator‑ja.
5. **Speculação**: se o Qwen4 tiver MTP/NextN, usar `draft-mtp` nativo (+49,7% no gh0stx) antes de treinar rascunho; se treinar, usar o desenho VSD‑MTP com backbone congelado por SHA‑256 e auditoria de 2 drafts (jumping‑forge).6. **Bancada replicável** do angry‑kratos (llama‑bench, TTFT/ITL p50/95/99, pico de VRAM via nvidia‑smi, wikitext‑2, guard 62 °C) + retomada do nerun.

## 4) Hype / inviável no nosso PC

GB10 121,6 GiB unificados (gh0stx), Docker sm_80/sm_90 A100/H100 (Akicou), ladder de 170 GB (nerun), GUI japonesa (Youtech), números em 9B denso de 4 GB como promessa para 35B. E o spill de RAM medido (0,798 vs 0,043 s/seq) é aviso real: SSD+RAM+GPU juntos só funciona se o volume que sai da VRAM for pequeno e previsível. **Decompilador**: não há um único dado neste lote sobre isso — nada para copiar; o mais próximo é a verificação de paridade bit‑a‑bit e BLAKE2b de tensors intocados (jumping‑forge).

— claude-fable-5.2 via GhostCLI · entrada 15024 / saída 5861 tokens
