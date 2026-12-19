<!-- modelo: claude-opus-5-5 -->
## 1) Técnicas e números do material
- **REAP** (Cerebras, arXiv 2510.13999; reprod. `joninco/reap`): saliency = gate do router × norma de ativação; supera merging e outras podas em SMoE de 20B–1T, com maior vantagem a 50%; quase lossless em code/tool-calling em Qwen3-Coder-480B e Kimi-K2 com 50% podado. Argumento contra merging: erro irredutível / "functional subspace collapse".
- **REAM** (`SamsungSAILMontreal/ream`, arXiv 2604.04356): merge-then-prune, `merge_size` 25%/50%; suporta camadas MTP (`Qwen3-Next-80B-A3B-Instruct-REAM`); suíte = 8 MC + IFEval, AIME25, GSM8K, GPQA-Diamond, HumanEval, LiveCodeBench.
- **REAL** (`anzr299/REAL`, Qwen3.6-35B-A3B): baseline GSM8K 87.87/89.08, MMLU 83.73. A 25%: SVD activation-aware **88.25/89.31, MMLU 79.80**; SVD plain MMLU 80.12; REAP MMLU 78.09; REAM MMLU 68.58. A 50%: REAM 79.23/80.44 (MMLU 51.64); REAP desaba (GSM8K 21.30, MMLU 61.67). Calibração 8/68/24 (c4/math/code), 2048 seqs (~846k tokens), rank 128.
- **Crucible**: `observe --samples 512` uma vez (scores independentes do ratio) → `compress --ratio 0.40` → `quantize W4A16` → `crucible-bench compare` com % de recuperação; variantes `pathfinder` (orçamento não-uniforme por camada), `task-aware`, `adaptive`, `--routing-aware`.
- **gemma3moe-builder**: "ativos, não totais, dirigem a latência de CPU"; build 8×top-2 (~213M ativos) ~90–210 tok/s e ~460 MB em Q4_K_M (Apple); benchmark varre `k` via `expert_used_count` em load time.- **eigendash (toy 3,4M params)**: 4-bit PPL 2.41 = baseline 2.41 e **0.96x** (sem speedup); slim 50% PPL 2.44; trim 50% PPL 26,00; merge 50% 18,94; drop 2 camadas MoE 3.26 @1.72x.- **CTCT-CT2**: em DeepSeek V4-Flash (9.315 amostras), maioria das camadas usa ~190 experts, mas L1–L2 só Expert 0 → daí a poda por camada.
- **Pipeline Qwen3.5-397B-A17B (primeiro repo)**: 512 amostras/2048 tokens, ~18h de calibração, ~2TB RAM; 59 testes × com/sem thinking = 118 runs; AWQ ~170GB (4-bit); 5 patches de vLLM.
- **LucaLucasX/REAP**: observação de routed expert IDs via SGLang + plano de retenção aplicado sobre safetensors shardados; router KD, experts residuais low-rank, alocação `Full/LowRank/Drop`.## 2) O que funciona / o que falhou

- **Funciona**: observar→plano JSON→aplicar nos shards com validação por tensor-hash e medição de bytes (LucaLucasX; `PLAN_PATH` no CTCT-CT2). Poda conservadora ~25% quase preserva GSM8K (REAL). Harness próprio de comparação (primeiro repo; `crucible-bench compare`).
- **Falhou**: REAM em Gemma 4 — "quebrado", o merge assume linearidade que experts **SiLU-gated** não têm (`peonist-ai/crucible`); risco direto no Qwen. `llm-compressor oneshot` rejeitou checkpoint MXFP4+FP8 já quantizado (LucaLucasX). No REAL, `mean-baseline` derrubou MMLU de 79.80→23.02 e quase toda a tabela de 50% ficou em ~22,95 — colapso de formato, não de capacidade. 4-bit sem ganho de velocidade em escala toy (eigendash).
## 3) O que o zylos deve copiar/combinar
1. **O pipeline do Crucible**, porque é o único do material que separa o passo caro (observação) do sweep de ratios e mede recuperação por execução — e separa poda de quantização "para uma quantização falhar nunca custar a poda".
2. **Poda por camada e não-uniforme** (CTCT-CT2 + `pathfinder`/`adaptive`), com `--routing-aware`, em ~25–30% em vez de 50%: no REAL, 50% destruiu REAP (GSM8K 21.30).
3. **Somar low-rank activation-aware (rank 128) nos experts fracos** — foi o que mais preservou acurácia (REAL 88.25/89.31 e MMLU 79.80, acima dos 78.09 do REAP a 25%).
4. **Router/decisão**: expor gate-values e IDs de rota (joninco `MODEL_ATTRS`; SGLang no LucaLucasX) e varrer `k`/`expert_used_count` em runtime como no gemma3moe — é o mecanismo natural para rascunho especulativo (k=1 no draft, k=8 na verificação) e para roteamento por tarefa (`task-aware`).
5. **"Decompilador"**: manter plano + `compression_metadata.json` fora dos pesos, aplicar em streaming sobre shardados com hash e medir bytes finais (LucaLucasX, CTCT-CT2, Crucible), mais um `correctness_test` estilo gemma3moe (MoE ≡ dense) antes/depois de cada reescrita. Nada no material trata de decompilar binários — não há o que copiar.
6. **Orçamento**: 56,8B × 4 bits ≈ 28,4 GB (é aritmética minha, não dado do material) — acima de 23,7 GB RAM + 6 GB VRAM. O material não traz nenhum sistema que caiba; sustenta o inverso: observação camada-a-camada para reduzir pico (CTCT-CT2) e latência dirigida por parâmetros ativos (gemma3moe), com k pequeno e offload SSD.

## 4) Hype / não serve no PC

2TB RAM, 18h de calibração, TP=8, AWQ 170GB (primeiro repo); Ascend NPU/CANN/HCCL (CTCT-CT2); ROCm gfx1151 (Crucible); MLX/Apple (eigendash; os 90–210 tok/s do gemma3moe); PPL 2.41 do eigendash (um seed, um modelo de 3.4M — o próprio repo diz "demo"); REAM como caminho seguro; Drop-Upcycling (Taishi-N324) e Sub-MoE, que exigem treino/otimização que a máquina não tem.

— claude-opus-5-5 via GhostCLI · entrada 14921 / saída 8074 tokens
