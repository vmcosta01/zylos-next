<!-- modelo: claude-fable-5.2 -->
## 1) Técnicas com números (só o que está no material)

- **nishantkluhera/Evolutionary-Model-Merging-for-Game-Related-Tasks**: genoma = por-pai × por-*faixa de camadas* `{peso, densidade}` (20–30 dims), CMA-ES com 120–150 avaliações; fitness = taxa de acerto **exata e verificável** (verifier com `Fraction`, sem `eval()`). Resultado: merge 1.5B = **43,5%** no Countdown (200 puzzles held-out) vs **24,0%** do melhor pai e **0,0%** de todos os merges padrão; 0,5B com ensemble 5 seeds = **24,8% ± 4,6%**, vencendo o melhor pai em 5/5. Receita achada: camada intermediária do instruct (`band1`=0,74) + math no embedding (0,16). Hardware: **RTX 3060 Laptop 6 GB, 16 GB RAM, Windows** — o mais próximo do PC do zylos.
- **Mdniloykhan/dfs-merging-blackbox-optimization** (arXiv:2605.12326): 291 grupos de parâmetros no Mistral-7B; **nenhum** método supera o pai mais forte no oficial (GSM8K 1.319q: Model B 36,77%; Unstructured DFS 34,85%±1,18; Structured DFS+CMA-ES 28,56%±2,63; DARE 23,88%; TIES 13,72%; DELLA 4,12% < Model A 6,67%). MMLU 14.042q: PS 50,40%; CMA-ES 43,08%; DELLA 26,93% (acaso = 25%). No subconjunto dev o mesmo CMA-ES faz **88,1%±1,1** — e desaba no oficial. Redução de **49,5%** do espaço de busca.
- **SouthpawIN/evolutionary-model-merging** (Darwin, arXiv:2605.14386): genoma de 14 dims (γ, α_attn/ffn/emb, ρA/ρB, **r0..r5** por blocos, τ, λ); `r_final = τ·r_MRI + (1−τ)·r_genome`, MRI = 0,5·Static + 0,5·Probe, τ converge **0,35–0,55**; Architecture Mapper `Comp = 0,5·Tipo + 0,3·Dim + 0,2·Param` (chegou a fundir Transformer+Mamba); CMA-ES pop 20–50, 20–50 gerações; número citado: **86,9% GPQA Diamond**, #6/1.252, zero gradientes. Traz `filter_for_gguf.py` e `real_benchmark.py`.- **kykim0/PriME** (EMNLP'25, arXiv:2503.18008): fusão evolutiva gradiente-free de **módulos PEFT**, até **+45%** de tarefa no LaMP (Llama-2-7b/3.1-8B/3.2-3B), sem alterar arquitetura.
- **tommasomncttn/mergenetic**: SLERP, Task Arithmetic, TIES, DARE, model soups + pymoo (GA, DE, CMA-ES, NSGA-II/III); fitness por LM-Eval Harness ou proxies baratos (IRT/amostragem); avisa que alguns métodos **exigem bfloat16**.
- **louisbrulenaudet/mergeKit** + fork **PRITHIVSAKTHIUR/mergekit-ops**: *out-of-core* com lazy tensor loading, roda "em CPU ou com apenas 8 GB de VRAM"; suporta **frankenmerging camada-a-camada**, extração de LoRA e **criar MoE a partir de modelos abertos**.- **MQasimJalil/M2N2**: fusão de nichos exige **inicialização comum** (seed fixa de pesos) para ser mergeável. Tabela de resultados truncada no material → sem números.
## 2) O que funciona / o que falhou**Funciona:** fusão evolutiva com fitness verificável em notebook de 6 GB (43,5% vs 24,0%, game repo); médias simples preservam conhecimento (PS 50,40% MMLU, dfs paper); mergekit out-of-core (README). **Falha:** merges padrão em modelos pequenos — 0,0% no Countdown e "perde 7–28% vs os pais" (game repo); TIES/DELLA quase no acaso (30,48%/26,93%); DELLA colapsa (4,12%); CMA-ES otimista em subset desasta no oficial; Game-of-24 = efeito de piso (≈0%); repos vazios/stub: kyegomez/EvoVLM-JP (só TODO), CEMM ("code coming soon"), fangyuan-ksgk (2×7B, SLERP, Modal), yjl745148 (README vazio).

## 3) O que o zylos deve copiar/combinar

1. **Genoma por faixas de camadas (20–30 dims, CMA-ES 120–150 evals)** do game repo — já provado no mesmo orçamento de VRAM/Windows; nada de 14 dims globais isolados.
2. **Fitness exato e verificável** por tarefa (não PPL nem LM-Eval como único sinal) + relatório **sempre** em held-out grande: é a lição do dfs paper (88,1% → 28,56%).
3. **r0..r5 + Architecture Mapper + τ** do Darwin para juntar componentes de arquiteturas diferentes (rascunho/decoder) sem crash; descartar o que não bate (`Comp` baixo → mantém pai A).
4. **MergeKit/mergekit-ops como camada de IO**: out-of-core + lazy loading = SSD/RAM/GPU juntos; **frankenmerging por camada é exatamente o "decompilador"** (abrir e reescrever o arquivo tensor a tensor); **"MoE de modelos abertos"** = montar os experts do A3B fundindo e treinar só o roteador.5. **PriME**: fundir **LoRA de domínio** (código, matemática, decompilação) em vez do MoE inteiro — caminho barato também para o roteador (gate + módulos).
6. **Engenharia de memória** do game repo: WeightBank int8, merge on-GPU em chunks, modelo persistente na GPU, fitness cache + resume.
7. **M2N2**: derivar todos os pais de um mesmo base-4bit com seed fixa → fundíveis.

## 4) Hype / não serve ao PC

- **86,9% GPQA (Darwin 27B)**: número de README de repo com 20 stars, e 20–50 gerações × 20–50 merges completos de um modelo grande é inviável em 6 GB.
- **"8 GB de VRAM"** do mergeKit é **maior** que os 6 GB do zylos → planejar streaming NVMe/CPU, não VRAM.
- **fangyuan-ksgk** (Modal/cloud), **CEMM** (sem código), **EvoVLM-JP** (stub), **SESiL/SELBAL** e **M2N2-CV** (visão, python 3.7): fora do alvo.
- **+45% do PriME** é ganho de personalização (LaMP), não de raciocínio.
- NSGA-II/III multi-objetivo e merges que exigem bfloat16 (aviso do mergenetic) são custo sem retorno aqui.
- Nada no material trata de decodificação especulativa; o mais próximo é o roteamento MoE do OmniSenter.

— claude-fable-5.2 via GhostCLI · entrada 12153 / saída 6696 tokens
