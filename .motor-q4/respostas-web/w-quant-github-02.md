<!-- modelo: claude-sonnet-5-5 -->
**Nota:** este chunk (parte 3/5) só contém material GitHub; não há posts do r/LocalLLaMA, HN ou resumos de arXiv aqui, então tudo abaixo vem dos READMEs/ledger dos repos.

## 1) Técnicas concretas + números**MixMoE v0.4.0** (trecho de `quant__github.json`): INT4 = 8 valores/int32, INT2 = 16 valores/int32 → um kernel único ramifica por experto em registradores e roda dentro de FULL CUDA Graph. Em verificação especulativa (M=4..16 drafts) tokens adjacentes compartilham 50–65% dos expertos (U≈20–40 únicos); um threadblock por slot relê os expertos quentes 2,5×–3,3×. Um pre-pass de bitmask de 1 CTA emite `tok_mask[u]` de 16 bits com 0 host syncs. Em L4 24 GB, a 2.50 b/w: M=8, 26/64 únicos → FP16 cuBLAS 4208,6 µs, v0.3.1 741,4 µs, v0.4.0 345,1 µs (12,20× vs FP16; 2,15× lossless); com SpecMoE B=16/B=12, 251,9/240,6 µs (3,08×); Zipf independente M=8 → 3,66× (17,56× vs FP16). `max_abs_err` vs FP32 entre 0,00024 e 0,00098.**ZhichengGuo-hit/moe-quant-mechanisms (TCQ)**: sensibilidade `s = usage × q`; variância cross-domain 103,6% de uso de roteamento, 0,3% de quantizabilidade intrínseca. Codebook uniforme derruba HumanEval do patch de math a 0,579; Lloyd-Max recupera +30–36 pt (0,579→0,939). Roteamento por token: top-8 exato só 18,7% (Jaccard 0,71), mas top-64 por camada sobreposto 91,2% → uso é estável, é a base para selecionar patches. Container de arquivo único multi-patch: base+patches = 23,01 GiB, bound set 1-patch 14,57 GiB; campo `domain` na requisição troca só ponteiros de índice por camada (µs, não bytes de peso), end-to-end em segundos; nó `mul_mat_id` misto com 100 rodadas alternadas `max|dNLL| = 0`; kernel LUT 2-bit AVX2 (`vpermps`). Cold load 69,6 s (23 GiB), decode 7,11 t/s (+17% vs iq2xxs); prefill é o eixo mais fraco. E-G8 em Inkling-2-Mini: TCQ-C ≈4,38 bpw faz 392/463 (84,5%) vs Q4 5,17 bpw 396 (85,3%), nenhuma célula significativa (q_BH mín. 0,2812); troca de domínio ΔNLL = −0,1106 nats/token, 100 trocas bit-idênticas a rodar um domínio.

**pjmalandrino/llvq-tetra** (Rust, Leech-lattice VQ, arXiv 2609.35465): Inkling-2-Mini LLVQ_S 8,78 GB @ 2,50 bpw, top-1 agreement 88,66% no WikiText-2 (16.376 posições); XS 7,75 GB/2,38 bpw/88,17%; XXS 7,14 GB/2,19 bpw/86,93%. Em L4, os três decodificam a 36 tok/s e ocupam 7.756 MiB após o load. `llvq serve` já usa loop especulativo (draft pela própria cabeça + cópias do contexto, verificação em um passe de até 8 linhas, respostas idênticas ao loop simples).

**c-juicy/Firm-MoE-with-Quant**: bits por experto por frequência de ativação + sensibilidade por camada (8-bit quente, ≤4-bit frio); scheduler C++/CUDA com LRU assíncrono sobrepondo H2D ao cálculo e prefetch por confiança; RTN e GPTQ. Sem números no README.

**Zincwolf/sage**: ESG + Adaptive Bit Split, payload 2,25 bpw, 95,3% da média BF16 em Qwen3-30B-A3B, 2,31–2,55× end-to-end (RTX 4090, batch 1). **AI9Stars/UniSVQ + LC-QAT**: Hadamard em blocos 128×128 + codebook linear (`hadaquant`, SM 80/86/89/90); Qwen3-1.7B 2-bit média 63,34 vs 64,10 FP16, mas após 8B tokens SFT cai a 58,43 vs 68,42 (GSM8K 70,36 vs 83,70; MATH 42,20 vs 71,20). **outmatic/mredencom TurboQuant**: 4-bit coseno >0,995, MSE ≤0,0095; Go: 7×–14× com >0,98 de coseno e sem dados de treino.

## 2) O que funciona vs o que falha na prática
Funciona: dedup/coalescência de expertos (MixMoE), LUT AVX2 de 2-bit com expertos em RAM (7,11 t/s), troca de patch por ponteiros (TCQ E-H4b), spec-decode com verificação em um passe (llvq-tetra v0.1.6). Falha: E-GQ/OneComp GPTQ bloqueado (~375 h; meta tensor crash em `device_map="auto"`); E-PS fechado — pré-processamento pre-SINQ em GGUF stock piora PPL +19,4% (Q2) / +15,4% (Q4); imatrix nocivo no Nemotron (GSM8K 0,305 vs 0,715 sem imatrix); E-G8g: regra κ̂ muda 0/72 decisões (margens 0,0163/0,0235).

## 3) O que o zylos copia

- **Container de arquivo único + ponteiros por domínio** (TCQ): é literalmente o "decompilador"/roteador — um arquivo, campos `domain` viram tabela de índices; troca em µs e serve para alternarExpert layouts sem recarregar.
- **Alocação por `usage × q`** (TCQ) combinada com **Firm-MoE**: 4 bits para expertos quentes/all-attention, ≤2,5 bpw para cold; o uso é o que importa (top-64 91,2% estável), não a sensibilidade intrínseca (0,3%).
- **LUT 2-bit AVX2 `vpermps` para expertos em RAM** + LRU/prefetch H2D: é o caminho SSD+RAM+GPU sem travar; e **bitmask pre-pass com 0 host syncs** evita stall no Windows.
- **Kernel coalescido tipo MixMoE** para o rascunho especulativo: M=8 dá 2,15× lossless (3,08× com B=16).
- **Testar imatrix on/off por família** (Nemotron mostra que pode custar 22 pt) e medir com McNemar+bootstrap — MDE ±5,6 pt em GSM8K-200.

## 4) Hype / não serve
QAT (LC-QAT) e GPTQ one-comp exigem cluster/deepspeed. Números do SAGE são 4090/Linux/CUDA 12.8. TurboQuant é para embeddings/KV, não pesos de MoE. "Melhor que todas" é frequentemente indetectável: TCQ declara-se demo de existência, ~5× atrás do near-volume em fidelidade de distribuição. CohenD/sota-edgecoder-llm-pruning tem descrição, 0 stars, zero números medidos.

— claude-sonnet-5-5 via GhostCLI · entrada 16318 / saída 5212 tokens
