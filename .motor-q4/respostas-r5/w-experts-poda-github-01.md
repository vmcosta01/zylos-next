<!-- modelo: claude-fable-5.2 -->
## (1) Técnicas concretas e números medidos

**REAP — "REAP the Experts" (arXiv:2510.13999, ICLR 2026, Lasby et al.)**, base de `CerebrasResearch/reap` e dos forks `joninco/reap`, `CTCT-CT2/reap_for_ascend`: saliency = valor do gate do router × norma média de ativação do expert; o readme afirma superar merging "especialmente a 50% de compressão" e compressão quase sem perda em código/tool-calling no Qwen3-Coder-480B e Kimi-K2 com 50% podado.

**Calibração documentada** (repo Qwen3.5-397B-A17B, REAP-15): `PRUNE_RATIO=0.15`, 512 amostras, seq 2048, mix 320 chat EN (ultrachat) / 96 estoniano / 96 código; ~18 h de calibração numa GPU com offload CPU; AWQ via llm-compressor para ~170 GB em 4-bit; exige 5 patches de vLLM 0.16 (registry `qwen3_5_moe_text`, `IsHybrid`/`SupportsMRoPE`, remap de chaves); verificação com 59 testes × com/sem thinking = 118 runs.

**REAL (anzr299/REAL), Qwen3.6-35B-A3B (40 camadas, 256 experts, top-8):** baseline GSM8K 87.87/89.08, MMLU 83.73; REAP 25% → 86.73/87.87 e MMLU 78.09; REAM 25% → 87.64/88.78 e MMLU 68.58; SVD activation-aware rank 128 → **88.25/89.31** e MMLU 79.80 (acima do baseline em GSM8K); a 50%: REAP 21.30/21.91, REAM 79.23/80.44. Calibração 8/68/24 c4/math/code, 2048 seqs, ~846k tokens.
**MoDES (ModelTC/MoDES, CVPR 2026, arXiv:2511.15690):** skipping dinâmico training-free; pular 88% dos experts no Qwen3-VL-MoE-30B-A3B dá **+10.67% (97.33 vs 86.66)** e **2.16× prefill / 1.26× decode**.

**Toy study (eigendash/moe-compression-study, 3.4M params):** slim 50% → PPL 2.44 vs 2.41; 4-bit → PPL 2.41 idêntico mas **0.96× (sem speedup)**; trim 50% → 26.00; merge 50% → 18.94; drop 2 camadas MoE → 3.26 a 1.72×.

## (2) O que funciona na prática (e o que falhou)

Esta parte do material só contém GitHub — **não há testimony de r/LocalLLaMA ou HN**. Logo, "prática" = auto-reporte dos repos:

- **Funciona:** REAP como caminho validado (`crucible`); *observar uma vez e varrer todos os ratios* (`crucible`: a observação é cara e *ratio-independent*); plano JSON reescrevendo safetensors em streaming sem carregar os `.pt` (`CTCT-CT2`, e o fluxo do `LucaLucasX/REAP`: SGLang devolve expert IDs → agrega saliency → `--keep 160` → aplica em shards).
- **Falhou:** llm-compressor oneshot **rejeitou checkpoint já quantizado** MXFP4/FP8 (LucaLucasX/REAP) → podar antes de quantizar; REAM **quebrado em Gemma 4** porque a fusão assume linearidade que experts SiLU-gated não têm (`crucible`); `mean-baseline` rank 256 desaba (REAL: GSM8K 32.07/33.06) e vários MMLU caem a ~22.95–23.02 (nível do acaso); quantizar não acelera em matrices pequenas (eigendash).
- **Ruído do tema:** `AmeeJoshi-MCA/Spotify-...PowerBI` é falso positivo — ignorar.
- **Insight estrutural:** análise do DeepSeek-V4-Flash (`CTCT-CT2`): 43 camadas, 256+1 experts, top-6, 9.315 amostras — a maioria das camadas cobre ~190 experts, mas **L1–L2 só escolhem o Expert 0** → orçamento deve ser por camada, nunca uniforme.

## (3) O que o zylos deve copiar/combinar
1. **Pipeline em 4 estágios separados** (como `crucible`): observar → podar → quantizar → medir, salvando entre etapas para uma quantização falha nunca custar o prune. Nunca partir de pesos pré-quantizados (lição do LucaLucasX).2. **Observação única e cacheada** em Rust, reusada para todos os ratios — é o passo caro; salvar plano JSON é exatamente o formato "decompilável" que o zylos quer abrir/reescrever.
3. **Orçamento por camada + `--routing-aware`** (protege experts cujo token não tem para onde ir), seguindo a distribuição real de L1–L2 do CTCT-CT2.
4. **Híbrido REAP + REAM + low-rank** nos experts mais fracos: REAL mostra SVD activation-aware a 25% superando o baseline em GSM8K, e REAM segurando 79.23 onde REAP a 50% desaba para 21.30 — combina os dois em vez de escolher.
5. **Router de decisão = `pathfinder`/`task-aware`** do crucible: poda dirigida ao domínio do rascunho, não a um corpus geral.
6. **MoDES para o rascunho especulativo:** limiar τ por token é training-free e medido em 1.26× de decode — encaixa num spec-decoder no mesmo MoE.7. **Disciplina do REAP-EXP** (`LucaLucasX`): manifest-first, hash de tensors retidos, calibração separada da avaliação — é o que torna um "decompilador" auditável.
8. **Rascunho pequeno + 4-bit puro** para o spec: o toy study mostra 4-bit com PPL idêntico (2.41), desde que se aceite que não há ganho de velocidade.

## (4) Hype ou o que não serve para este PC

- **~2 TB de RAM / ~18 h de calibração / `--tensor-parallel-size 8`** (repo Qwen3.5-397B): inviável aqui.
- **MoDES**: os scripts assumem 8× A100/H100 e o alvo é MLLM; copie só a ideia do limiar τ, não o setup.
- **AWQ/FP8/MXFP4 via vLLM**: todo o material serve modelos com vLLM/vLLM-Ascend; nada mede latência em 6 GB de VRAM + offload DDR5.
- **"Speedup" prometido por quantização**: desmentido a esta escala (0.96×, eigendash).
- **Sub-MoE (AAAI 2026, arXiv:2506.23266)**: 1 star, "abstract coming soon", zero números — só bibliografia.
- **Números de 50% do REAP** (GSM8K 21.30): poda agressiva uniforme é exatamente o que quebra um modelo de 35B num PC só.

— claude-fable-5.2 via GhostCLI · entrada 15016 / saída 5911 tokens
