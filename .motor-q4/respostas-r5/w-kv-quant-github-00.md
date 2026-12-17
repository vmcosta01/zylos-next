<!-- modelo: claude-fable-5.2 -->
## 1. Técnicas e números (só do material)

**TurboQuant** (`0xSero/turboquant`, ICLR'26 / arXiv:2504.19874; 3-bit K + 2-bit V, Triton+vLLM): no Qwen3.5-**35B-A3B** (8×3090, TP=8) economizou **30,9% do KV** porque só comprime as 10 camadas de atenção cheia das 40 — as 30 lineares são incompressíveis; num transformer denso puro seriam **77% (4,4×)**. Cos-sim: K 3-bit = 1,000000; **V 2-bit = 0,940 (gargalo)**; V 4-bit = 0,997 (recomendado). Contexto 1.411.680→2.043.808 (1,45×). Agulhas 4/5 em todas as comprimentos.
**OSCAR** (`FutureMLS-Lab/OSCAR`, arXiv:2605.17757): rotação espectral **offline** por camada + clipping calibrado por covariância atenção-sensível; INT2 + sink BF16 + janela recente ≈ **8× menos KV**, até **7× throughput** em batch grande e **3× em decode batch-1**. Já em llama.cpp (fork `zhongzhu`), SGLang e PG para vLLM; **RotationZoo + GGUF prontos** (`*-rot-kv.gguf`); preview para qwen3.5 35B-A3B com `SGLANG_LLOYD_MAX=1`.
**KVarN** (`huawei-csl`, vLLM nativo, *calibration-free*): 3–5× capacidade, ~1,3× throughput FP16, **~2,4× throughput do TurboQuant**; no Claude Fable 5.2-4.7-Flash (MLA): 401→377 tok/s @32K (0,94×) e **313K→865K tokens (2,77×)**. Cita o blog do vLLM: TurboQuant perde **40–52% de throughput** por 2,3–3,7× de capacidade.

**KVQuant** (`SqueezeAILab`, NeurIPS'24): K por-canais **pré-RoPE**, NUQ, dense-and-sparse, outliers *capados* (tamanho fixo/token) e ~5 sinks fp16. Exige calibração (Fisher).
**KIVI** (`jy-yuan`, ICML'24): K por-canais + V por-token 2-bit, tuning-free; pico −2,6×, throughput 2,35–3,47×; já expõe `group_size` e `residual_length`.
**quant.cpp** (`quantumaikr`, C puro, 17,6K LOC, GGUF): 128 tokens fp32 + resto 4-bit = PPL **19,39 vs 19,41 (−0,1%)**, KV 7,17→2,33 GB, **+13%**; 4-bit chapado = 20,02 (+3,1%). Em M1 Pro 16GB: 128K sai de OOM para 9,5 GB a 0,8 tok/s.
**KVSplit** (Apple/Metal): **K8V4 = 41% da VRAM, +0,86% PPL, +5,7% speed**; K4V4 = 28% mas +6,15% PPL.
**BasinKV** (`zellige-ai`, OasisKV arXiv:2608.08097): KV esparsa em **RAM pinned/NVMe**, working set W=2048 por head, prefetch PCIe sobreposto ao cálculo das camadas anteriores, shapes estáticas → CUDA graphs intactos. *(Seção de benchmarks veio truncada.)***tool-eval-bench**: 109 cenários, **KL drift** (forward KL top-K, JSD, top-1 agreement, near-tie flips), sweep até 128K, needle-in-haystack e checagem de `llama.cpp /v1/systemone` (modelos de decisão).

## 2. O que funciona de verdade / o que falhou

- Funciona: K4/8-bit e K8V4 (baixíssima perda); manter **sinks + janela recente em precisão cheia** aparece vitorioso em quatro repositórios independentes (KVQuant, KIVI, OSCAR, quant.cpp). V 2-bit é o ponto que degrada (0,940 — TurboQuant).- Falhou/limitou: quantizar só parte do KV (30,9% no MoE híbrido); calibração obrigatória (KVQuant) é atrito; KVSplit reporta ~54.000 tok/s a 8K — plausível só como média de batch, não como decode real; BasinKV entrega banda de PCIe, e quant.cpp a 0,8–1,6 tok/s em 65K–128K mostra o teto de hardware de consumidor. Todos os números são **autodeclarados**, em Hardware muito acima do nosso.

## 3. O que o zylos deve copiar/combinar

1. **Esqueleto de offload do BasinKV** (W=2048 por head, RAM pinned + NVMe, prefetch sobreposto) — é a única peça que literalmente faz SSD+RAM+GPU juntos sem travar; em Rust dá para reimplementar do zero.2. **K8V4 como padrão + K4V2 só nas camadas de atenção cheia** (lição TurboQuant: MoE híbrido quase não ganha; e KVQuant/KIVI: K é mais sensível que V).
3. **Janela de 128 tokens em fp32 + sinks fp16** — custo ~0,1% de PPL (quant.cpp/KVQuant).
4. **Rotação offline estilo OSCAR, mas pré-calculada e gravada no arquivo** (RotationZoo → nós podemos embutir um formato próprio, no espírito do GGUF de quant.cpp): calibração roda uma vez, o runtime fica *calibration-free* como o KVarN.
5. **Orçamento de throughput**: usar o KVarN/TurboQuant como régua (não aceitar compressão que custe mais throughput do que capacidade).
6. **Adotar tool-eval-bench** como suite de aceitação: KL drift + needle + throughput é exatamente a prova de "melhor que as existentes"; e `/v1/systemone` é a única ponte do material para o **roteador**.
7. Rascunho especulativo: o único ganho medido relevante aqui é **decode batch-1** (OSCAR 3×) — use-o para acelerar o draft, não para batch.

## 4. Hype / o que não serve no PC

- vLLM/SGLang (TurboQuant, KVarN, OSCAR-SGLang) exigem VRAM sobrando; KVarN ainda avisa que em GPU apertada o profilador CUDA engole a pool. Nada disso cabe numa RTX 3050 6 GB com pesos de 56,8 B.
- Metátricas de 8×3090/5090/A100 e os "15×/7×" do OSCAR em Metal não são extrapoláveis.- "Beyond RAG / 128K no laptop" (quant.cpp): tecnicamente real, mas 0,8 tok/s não é usável como produto.- K4V4 (28% de VRAM) só se você aceitar ~6% de PPL.
- O **decompilador** não tem correspondente no material: o mais próximo é reescrever GGUF (quant.cpp/OSCAR) — para binários arbitrários, trate como escopo separado, não como feature de kv-quant.

— claude-fable-5.2 via GhostCLI · entrada 14994 / saída 5851 tokens
