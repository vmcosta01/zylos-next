<!-- modelo: claude-sonnet-5-5 -->
## 1) Técnicas e números que realmente aparecem no material
- **TaskVectorBasis** (`uiuctml/TaskVectorBasis`, TMLR / arXiv 2502.01015): comprime T vetores de tarefa em M<T bases (autoencoder/PCA), com garantias de generalização na soma e bounds de *unlearning* dependentes da qualidade de reconstrução; às vezes supera a coleção completa de task vectors reduzindo storage. Checkpoint `ViT-B-32_AE_M4_8task` (M=4 p/ 8 tarefas). **Zero** números de tok/s, RAM ou KLD; é ViT-visão, não LLM.
- **`omarkamali/residuals`**: θ_r = θ_instruct − θ_base; "~2000x mais eficiente em compute" que instruction-tuning completo (claim do paper da Samsung citado no README); residual de LLaMA 3.1 melhora LLaMA 3 base → portabilidade entre versões.
- **`SKB-18/model-merging`**: matemática de SLERP, TIES (TRIm → eleição de sinal → merge disjunto) e DARE (drop Bernoulli até 90%, rescale 1/(1−p)). Engenharia útil: **Precision Guard** (fp32 em somas/trig para evitar underflow/overflow), buffer preservation, **layer regex filter** (merge atenção, congela MLP), key verification; 34/34 testes. Exemplo: 494.032.896 params totais, 450.123.000 mesclados, 43.905.800 filtrados por regex.
- **`raosiddharthp/FusionLM`**: o único número **medido** é MMLU 61,7% no DARE‑TIES (lm‑eval‑harness v0.4.2, T4×2, 4‑bit, 100 amostras/tarefa, 5‑shot, seed 42; ciências sociais 72,7%, humanidades 65,1%). Merge em Apple M1 8GB com mergekit 0.1.4, ~7 min, 1748 tensors; config recomendada density=0.6, weight_quant=0.4, weight_comms=0.6, vinda de sweep 3×3. **FinQA 68,0 / TAT‑QA 61,1 e a latência ~400 ms vs 850 ms são metas de design, não medições** (repo avisa isso). Ensemble de logits: 67,2 MMLU a 2× custo.
- **`alexandrmotologa/mergestudio`**: readers **mmap de safetensors + writers chunked → memória limitada ao tamanho de um tensor, não do modelo**. Mais frankenmerge (fatiar camadas, remapear chaves, cirurgia em config.json), task‑vector negation, `analyze-divergence` (cosseno/Frobenius → pesos por camada), vocab surgery, health audit (NaN/inf/variância de norma), export GGUF/Ollama. Cobertura 88%, sem números de RAM medidos.
- **`facebookresearch/llm_souping`** (arXiv 2511.13254): **SoCE (Soup Of Category Experts)** — seleção de expertos sensível à categoria via composição do benchmark; SOTA no Berkeley Function Calling Leaderboard; maior correlação de Pearson entre categorias. Só Llama 8B/70B; ~50 GB (8B) e ~400 GB (70B) de disco. Regras do próprio repo: só soup de derivados do **mesmo** pré‑treinado; nunca misturar unaligned com aligned.- **`Aditya-PS-05/indictrans2-conversational`**: replay ~1:1 + soup WiSE‑FT **α=0,6** → **+6,2 chrF2 médio em 21 línguas (p ≤ 0,004)** com FLORES −0,17 (empate, ±0,7); FT ingênuo dava +5,4 no Hindi mas **−3,9 no FLORES**.

## 2) O que funciona na prática (e o que falha)
⚠️ Esta parte 1 só traz READMEs de repositório — **não há comentários de r/LocalLLaMA nem HN aqui**; logo não posso atribuir nada a "usuários". A prática verificável é: (a) FusionLM mediu só MMLU, e o valor medido (61,7) fica **abaixo** do ensemble de logits (67,2) — ou seja, o "merge vence" dele depende das metas não medidas; (b) o repo do indictrans2 é honesto e diz que o ganho de +6,2 é de **métrica**, e o estudo cego humano/juiz LLM "inclina para paridade/base"; (c) llm_souping alega SOTA em BFCL mas só em Llama. Falhas declaradas: CPT num modelo instruct causa esquecimento catastrófico (residuals); SLERP colapsa variância e piora PPL (SKB‑18).

## 3) O que o zylos deve copiar/combinar

1. **mmap + streaming por tensor (mergestudio)** é o único mecanismo do material que dissociia RAM do tamanho do modelo — base para o pipeline Rust com SSD+RAM+VRAM.
2. **Precision Guard + buffer preservation + layer regex (SKB‑18)** antes de qualquer merge em 4‑bit; a regex é o gancho natural para isolar blocos (atenção vs. MLP/expertos) — extrapolação minha para MoE, não está no material.3. **SoCE como conceito de roteador** (llm_souping): seleção de experto por categoria ≒ decisão do router; combine com **negation do mergestudio** para anti‑refusal/unlearning.
4. **Replay + soup α≈0,6** (indictrans2) como âncora anti‑esquecimento depois de qualquer CPT no base.
5. **Bases AE/PCA de deltas** (TaskVectorBasis) para guardar muitos deltas compactados — validar antes, pois o repo é visão.

## 4) Hype / não serve no seu PC
- `lucastsui/ModelSoup`: colisão de nome; é busca evolutiva de hipóteses (resultado: +57%/década em preços de Londres), **não** é merging.
- `waitfor-night/...PEFT-Adapter` e `mananparikh1307/...`: README vazio, sem conteúdo.
- Caminho 70B do llm_souping (~400 GB de disco) e todo o stack Python/torch/conda/sglang: não roda em Rust nem cabe em 23,7 GB + 6 GB.
- flow‑merge promete "merge sem GPU", mas o exemplo é Qwen1.5‑**0.5B** — nada extrapolável para 56,8 B.
- **Nenhuma** fonte cobre MoE, KLD, tok/s, roteamento, rascunho especulativo ou decompilador de binário. Isso tem que vir das partes 2 e 3.

— claude-sonnet-5-5 via GhostCLI · entrada 13327 / saída 5942 tokens
