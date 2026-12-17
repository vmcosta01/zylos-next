<!-- modelo: claude-opus-5-5 -->
**Aviso:** o trecho é *prosa de README*, não fonte. Abaixo, afirmações documentais do autor — não verifiquei implementação.

**1) O que faz**
- `compiler.py measure|allocate` + `quantize.py --program/--plan`: pipeline de 3 etapas (medir KL de uma peça por vez, resto exato → alocar → construir e pontuar).
- `accuracy_quant.py`: `focused_contest_token_weights`, `token_features_from_logits`, `allocate_accuracy_first`, `AccuracyFirstPolicy`.
- `row_importance.py` / `rowgroup_alloc.py` + `quantize.py` (`lm2Build`): PTQ por linha com Fisher, formato `opgraph-packed-1`.
- `gguf_compiler.py`: emite tipos nativos GGUF p/ llama.cpp; `public_eval.py` pontua quantizações alheias. `finetune.py`: destilação proximal.
- `runtime_mlx/*`, `turbo4/`, `sentinel.py`: runtimes Metal/Apple e monitor de "decepção".

**2) Quantização, calibração, bits, formato, métrica**
- Lloyd–Max + trellis + codebooks e-means (1–4 bits), 1.520 grupos de linhas; QEP α=0.5; Hessians com 10× peso em dígito; `--embed-order sfisher-mix` (50/50 Softmax-Fisher × frequência).
- Calibração: 384 problemas MATH greedy em janelas de 2.048 tokens + soluções destiladas e checar-corrigidas — não texto cru.
- Alocação: knapsack por KL somado (baseline) ou solver de 3 estágios (greedy → troca par a par → DP de fronteira) sob orçamento de bytes exato, incluindo headers, escalas FP16 e padding. Realocação a paridade de bytes durante o treino (`--realloc-at/--rebuild-at/--realloc-max-delta 1`).
- Formato: `lamq.json`, `opgraph-packed-1`, `turbo4-packed-1`, GGUF. Roundtrip pack/unpack: erro 0.0.
- Métrica: KL vs. original + holdout selado de 200 itens/5 eixos, 3 seeds, McNemar pareado.

**3) CPU vs GPU**
Só `allocate` e os testes são declaradamente CPU (`OPGRAPH_DEVICE=cpu`). `measure`, `quantize`, Fisher e `accuracy_quant` (PyTorch) pedem GPU; jobs rodam 1 GPU + 8 cores.

**4) Números**
- SmolLM2-360M: 2.312 medidas ≈50 min (L40S); 3,044 bits → ppl 16,64 vs 15,31, KL 0,0926.
- lm2: calibração 15 min, build 37 min (H100), finetune 2,7 h (B200).
- A 2,25 bits, cortar KL em 16% (0,0620→0,0521) derrubou acurácia 29,78→11,80: KL isolada mente.
- A 3,00 bits: 92% do BF16; HumanEval 89,2% vs 90,8% (e o baseline fork-margin fez 49,00 vs 48,34 — a comparação não é unânime).
- LoRA rank 8 do Qwen4-35B-A3B: 21,380 GB, 87,9 tok/s — num M5 Max.

**5) zylos**
Copiar: o protocolo medir→alocar→pontuar com holdout selado e teste pareado; a fórmula do termo de contenda `exp(-margin)*max(0,p2-p_tail)/(p2+p_tail)` para ponderar Hessians; o solver de 3 estágios com orçamento de bytes exato (portável a Rust, sem torch); mirar GGUF + llama.cpp em vez de runtime próprio; realocação a paridade de bytes.
Não serve: tudo MLX/Metal/turbo4/Sentinel (RTX 3050 não ganha nada disso); os tempos de H100/B200; contexto 32k e cache de 20 GB; e sobretudo "melhorar" via finetune/LoRA de 35B — 21 GB de pico é inviável em 6 GB VRAM + 23,7 GB RAM.
Realidade: 56,8 B ≈ 18 GB a 4 bits; com streaming NVMe+RAM os ~3 B ativos ajudam, mas o gargalo vira banda de SSD — espere poucos tok/s. Escopo viável: quantizar você mesmo com texto de calibração seu e escolher alocação por holdout; não retreinar.

— claude-opus-5-5 via GhostCLI · entrada 7534 / saída 5595 tokens
