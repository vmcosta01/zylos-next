<!-- modelo: claude-opus-5-5 -->
## 1) O que este trecho faz de verdade
- Não é código: é um changelog de **prefill** (engenharia de inferência em C, repo de celular). Os eixos são: `NORD_MAXT` 16→128 (buffers de experts empacotados por slot: `[8*MAXT][MAXT]` → `[8*MAXT]`, `ActBuf` único por slot), `NORD_MAXV` para logits, `forward()` que retornava −1 silenciosamente quando `--batch 32`.
- Recorrência **GDN em sub-blocos alinhados a múltiplos de 16** para que a ordem de soma em float não dependa do agrupamento → batch 64/128 dá os mesmos bits que batch 16.
- **Cache de prompt no serve**: snapshots (GDN+conv+PLE, KV, KV do MTP) gravados só em pontos 16-alinhados; reuso via `NORD_CACHE_LIVE` / `NORD_NOCACHE` / `NORD_SERVE_LOG`.
- `nordchat.c`: memoização do `<|im_end|>` duplicava token no histórico (bug de template, só no fonte).

## 2) Quantização, calibração, bits por peça, formato, métrica
**Nada.** Não há algoritmo de quantização, calibration set, alocação de bits por camada/experto, formato de arquivo, KL, nem holdout/perplexity. Só aparece "int8 compute floor". Este doc é 100% speed/infra, 0% qualidade de modelo.
## 3) CPU vs GPU
- **CPU**: tudo. Kernels do host são **scalares** (tempo não cai com batch) → 1,3 tok/s; no phone NEON, piso de 20–25 ms/tok.
- **GPU/HVX**: offload **limitado a N ≤ 16**, e só para logits/parts pontuais. Prefill nunca vai para a GPU.

## 4) Números concretos
- MB de pesos lidos por token de prompt: 200 (b16) → 182 → **74** (b64) → **47** (b128); experts distintos por camada: 52 → 103 → 132.
- Head de saída: 286 MB de leitura da matriz de vocab evitada por chunk não-final.
- Host: ~1,3 tok/s; estimate phone: 1,6–2,3×; RAM host 15,86 → 15,91 GB (+45 MB).
- Snapshot: 66 MB fixo (GDN 63) + 20,5 KB/tok KV + 2 KB/tok MTP; ~160 MB a 4k tok, ~110 MB system-turn; pior caso +320 MB.
- Serve, follow-up 130 tok: 95,7 → 74,0 s; terceiro turno 204 tok: 148 → 59,6 s; regenerate: 8,9 s.
- Bug antigo: corte em sp=40 (não múltiplo de 16) virou o token 20 do primeiro pedido (1236 vs 4936).

## 5) Para o zylos
**Copiar (ideias/protocolo):**
- **Chunking grande de prefill** com medição de MB/token vs "experts distintos" — exatamente o trade-off que decide o rate em streaming SSD/RAM/VRAM.- **Snapshot de prefixo em fronte alinhadas** (fim do prompt anterior, system turn) + custo em bytes por token: vale para 23,7 GB de RAM.
- **Disciplina de bit-exatidão**: testar batch 16 vs 64 vs 128 e exigir `tokens:` idênticos. É o melhor teste de regressão do doc.
- Kill-switches por env var e `PREFILLPROF`/`NORD_PROF` para custo por op.

**Não serve:**
- Offload a N ≤ 16 e kernels escalares: o zylos quer a RTX 3050 no prefill inteiro, não em 16 tokens.
- Assunção NEON/phone, 1,3 tok/s, 58 ms/tok: irrelevantes.
- **Zero** sobre quantizar/melhorar o modelo: para a segunda metade do objetivo do zylos, este arquivo não dá nada.

— claude-opus-5-5 via GhostCLI · entrada 1912 / saída 1957 tokens
