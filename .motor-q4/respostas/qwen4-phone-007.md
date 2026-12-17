<!-- modelo: claude-fable-5.2 -->
**Aviso:** `HISTORY.md` é diário de engenharia datado, não código. Não há funções/classes — só nomes de artefatos: `srv_gate.sh`, `calib/eval.txt`, `ho60.txt`, `ho2.txt`, `draft.cfg`, `engine.args.prev-*`, binários `nord`/`nord.r9`, `d4-hc`, `d-qkv-iq4`, `router-e256-q8.gguf`, `quant/logs/kldho-*.log`.**1) O que acontece de verdade**
Ciclo: imatrix → sweep de formato por bloco → montagem de *trunk* (densos) + experts → gate → ship ou rollback. Cada release é um arquivo de args; `nord` é symlink para `nord.r9`, com fallback `r4`.
**2) Quantização, calibração, bits, formato, qualidade, velocidade**
- Calibração: imatrix do Q8_0 sobre `calib.txt`, 300 chunks.
- Experts: IQ2_XXS/IQ2_S/IQ2_XS/IQ3, V2K4 e **NVQ2 a 2,14 bpw**; v2 = re-encode tipo GPTQ; v3a/v3hi = destilação KL (estágio-3) de escalas e codebooks atravessando o modelo.
- Bits por peça: densos a Q8, depois hc IQ4_NL, hc Q4_1, `qkv_gate` Q4S/IQ4_NL, router Q8, saída 4-bit com recheck top-32.
- Alocação: **sem pruning** — 256/256 experts; quentes (192/layer) em hugepages, frios do flash; rank por imatrix e depois por tráfego real de router (chat/code).
- Formato: GGUF-like, `--dense` como side file; nada é especificado aqui.
- Qualidade: PPL + KLD + *same-top-token* vs Q8_0 em 3 textos (eval PPL 4.11; ho60 2.167, bar ≥80%, depois 88%; ho2 3.023).
- Velocidade: decode tok/s pelo servidor real, via gate; proibido comparar rodadas diferentes.
**3) CPU vs GPU**
Motor `nord` = CPU puro (hugepages 8×1 GB, kernel 4.19). Offload OpenCL Adreno foi **mais lento** (dividiu banda de DRAM). GPU só no host: treino do head MTP (h2) e stage-3.

**4) Números concretos**
3,3–3,76 (llama.cpp stock) → 4,72 (motor próprio); experts 27 ms vs 50 ms/token; r9 8,76 no gate, 9,72 live; pth 0,9 vs 0,8 = +1,9% code / +6% chat; r9 = 119,7 ms/token (denso 40%, experts 38%, GDN/attn 9%, MTP 9%), teto ~17; held-out 90,46%, ho2 83,57%; eval 4.465 vs 4.715.

**5) Zylos: copiar vs não copiar**
**Copiar:** (a) protocolo de gate com holdout + bar explícito e rollback; (b) imatrix + *same-top-token* como métrica de ship; (c) separar trunk/experts e gastar bits onde dói (qkv, head, router) — ΔKLD ~0 é a régua; (d) **rank de calor real** para decidir RAM vs SSD: encaixa direto no seu SSD+RAM+VRAM; (e) *fake-quant* holdout antes de treinar; (f) nunca podar expert — streamar o frio.
**Não serve:** (a) tok/s absolutos do Nord; (b) hugepages, UFS, Hexagon/DSP; (c) MTP/draft trees e o otimização de banda de DRAM — no PC, gargalo é 6 GB de VRAM e PCIe, não RAM; (d) nada reprodutível: o log não traz código nem formato de arquivo; (e) "quantizar e melhorar" exige GPU, dataset e teacher logits (3×12,7 GB) — planeje isso como fase própria.

— claude-fable-5.2 via GhostCLI · entrada 5566 / saída 2715 tokens
