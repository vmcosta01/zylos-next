<!-- modelo: claude-opus-5-5 -->
## 1. O que este arquivo faz (e o que não faz)

**Não há código aqui.** `manifest.json` é um *pack manifest*: nomeia artefatos, dá SHA‑256 por arquivo, declara knobs de runtime (`env`) e anotações de orçamento de memória. Não existem funções/classes — a lógica real está em arquivos referenciados e ausentes: `phone/mkargs.py` (calcula quantos experts residem em RAM), `engine/vision/README.md` e o engine `nord-r13`. Qualquer análise de algoritmo a partir deste JSON seria chute.

## 2. Quantização / calibração / formato / qualidade

- **Formato (inferível pelos nomes):** split em `trunk-slim.gguf` (atenção/denso), `qwen4-experts-nvq2-v3hi.nvq` (container próprio `.nvq`, 2‑bit), `nvq-rank-chat.bin` (correção low‑rank separada — padrão "bit baixo + resíduo"), `nord-mtp-h4s300.gguf` + `mtp2-exp-q2r.gguf` (draft MTP quantizado separado), `mmproj-qwen4.gguf` (visão).
- **Calibração:** nenhuma presente. `hot_target` é *orçamento de RAM*, não calibração.
- **Bits por peça:** não está no manifesto. Não dá para derivar bits/parâmetro só daqui.
- **Qualidade:** um único número, `87.4%` em holdout *same‑top* vs. modelo completo. **Sem KL, sem perplexidade, sem conjunto de validação descrito.** Métrica fraca e não comparável.
- **Velocidade:** só números de produto final (11,9–12 tok/s; visão ~17 s/foto).## 3. CPU vs GPU

Nada aqui faz dispatch. Pista única e reveladora: a visão em Q8_0 roda nos **big cores (CPU)**, nem em NPU/GPU. Em PC, este arquivo não diz o que vai para CUDA.

## 4. Números concretos
- `843.264 B`/expert × 40 × 256 = **8,64 GB** de experts; com `hot_target=192` → **6,48 GB** residentes.
- `ctx_bytes_per_token = 27.796 B` = 20.480 KV (10 camadas atenamentais × 2 KV heads × 256 × K+V × fp16) + 3.200 (QSA) + 2.048+2.048 (MTP) + 20.
- `ctx_min 8192` → 228 MB; `ctx_max 1.048.576` → **29,1 GB** (inviável).- `fixed_gb 4,96`, `min_ram_gb 3,5`, `NORD_TOPK=4` de 256, `stop_token 248046`.- **Inconsistência:** "4096 tokens a 82 KB/token (5,3 GB)" não fecha — 4096×82 KB ≈ 336 MB. O orçamento só fecha contando os experts residentes (4,96 + ~6,5 + 0,34 ≈ 11,9 GB). Verificar contra `mkargs.py`.

## 5. zylos: copiar / não copiar

**Copiar:** (a) o **split trunk/experts em arquivos separados** — exatamente o certo para 3B ativos com 6 GB de VRAM; (b) a **fórmula de `ctx_bytes_per_token`** (recalcule com os seus números); (c) o **protocolo de orçamento** `fixed + hot_experts + ctx = RAM_total`, com solver trocando experts vs. contexto; (d) **tiering hot/cold + `COLDLAST=1`** (cold por último → esconde prefetch); (e) SHA‑256 por artefato — essencial num pipeline de requantização reprodutível.
**Não serve:** `ctx_max` 1M; os valores 192/4,96 GB (calibrados em 11,9 GB + Android); as suposições ARM/Android (`nordvis-android`, "big cores"); a string opaca `0:10:1:0:0.9` (não copie o formato de codificação); e o top‑k 4/256 com 87,4% — é o teto de qualidade que você herdaria.

— claude-opus-5-5 via GhostCLI · entrada 2313 / saída 5028 tokens
