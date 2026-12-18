<!-- modelo: claude-sonnet-5-5 -->
## 1) Técnicas concretas e números (só o que está no material)
**Compressão/expertos**
- **FlexMoE** (arXiv 2606.27866v2): pós-treinamento "one-for-all", ordena canais FFN por importância para criar um *espaço de pesos fatiável* compartilhado entre orçamentos; **~99,8% do desempenho base cortando 50% dos parâmetros de experts roteados no Qwen2-57B-A14B, sem fine-tune de recuperação**; um único fine-tune de orçamento médio transfere para orçamentos não vistos; *kernel co-design* permite troca de orçamento em runtime.
- **QuantMoE-Bench** (2406.08155v2): quantização MoE *structure-aware* — experts compartilhados (acessados por todos os tokens) precisam de mais bits que experts condicionados a token. Dois modelos MoE, seis tarefas; **o resumo não traz números**.
- **Scaling Law for QAT** (2505.14302v1, 268 experimentos QAT): em W4A4 o gargalo é **erro de ativação na camada FC2 por outliers**; mixed precision faz peso e ativação convergirem; erro cresce com grupos mais grossos.- **PrefixQuant** (2410.05265v2, repo `ChenMnZ/PrefixQuant`): prefixar tokens outliers no KV cache (training-free, ~1 min p/ Llama-3-70B); **+3,08 e +2,85 pontos** sobre SpinQuant em 5 tarefas zero-shot (W4A4KV4, Llama-3-8B, dinâmico/estático); **2,74× prefill e 2,16× decode**.
- **LC-QAT** (2606.10531v3, repo `AI9Stars/UniSVQ`): 2-bit VQ weight-only batendo QAT SOTA com **0,1%–10% dos dados de treino**.
- **BCJR-QAT** (2605.10655v1): kernel Triton fundido **6,57×** em GPU de consumo; no Llama-3.2-1B a 2 bpw com **destilação forward-KL**, −0,084 PPL (WikiText-2) vs QTIP-PTQ em camada única; pular a fase T alta evita overshoot.
- **MoE++** (2410.07348v1): experts de custo zero (zero/copy/constant), **1,1–2,1×** no forward dos experts (texto truncado).

**Offloading/local (o mais relevante para nós)**
- **DALI** (2602.03495v1, "MoE inference on local PCs"): atribuição dinâmica CPU/GPU como problema 0-1 resolvido por *Greedy Assignment* em runtime; **prefetching por resíduo inter-camada**; política de substituição em cache sensível à carga. Sem números no resumo.
- **AcceptMoE** (2608.02989v2): seletor de experts no verificador; **90,63% vs 90,90%** do EAGLE-3 com roteamento natural (≤0,27 pp); poda sensível a residência em cache: **−0,27 pp**; **1,290×** throughput (SGLang, batch 1).
- **SpQt / "Practical activation sparsity…"** (2511.04477v2): layout zigzag por ativação quantizada + balanceamento de threads + detecção de não-zero dentro de kernels que já rodam (norm) → sem kernel launch extra. Citando o estado da arte: esparsidade pula **40–50% dos pesos sem retreinar**, incluso em modelos quantizados; integrado ao **llama.cpp** e testado em **5 dispositivos, telefone a desktop, Apple e NVIDIA**.- **RIVET** (2612.01990v1): self-speculative **training-free e lossless** para MoE — feedback do verificador pula FFNs, estatísticas do roteador definem orçamento por camada, scores do roteador escolhem experts; **até 1,55×**.

## 2) O que funciona na prática segundo usuários
**Nada nesta parte 1**: o material é 100% resumos de arXiv; não há posts do r/LocalLLaMA, HN ou comentários de repositório. Não vou inferir "funcionou" a partir de abstract.
## 3) O que o zylos deve copiar/combinar
1. **Fatia por orçamento estilo FlexMoE** como formato de arquivo: espaço de pesos fatiável, canais ordenados por importância. Isso dá ao "decompilador" um artefato **re-escrevível e auditável** — você abre, corta e fecha orçamento sem recriar checkpoints.2. **Bits não uniformes por papel**: mais bits nos shared experts (QuantMoE-Bench) e proteja **FC2/ativações** com mixed precision (Scaling Law QAT). É aqui que dá para ser "melhor que todas": ninguém paga o mesmo custo de bits onde ele não importa.
3. **PrefixQuant** para outliers de token em W4A4: ganho de precisão é training-free e o ganho de 2,74×/2,16× em prefill/decode é exatamente o que faltaria no decode do laptop.
4. **DALI + AcceptMoE juntos**: atribuição gulosa CPU/GPU em runtime e prefetch por resíduo (DALI), mas trocando "adivinhar e prefetch" por **elegibilidade condicionada à residência em cache** (AcceptMoE) — isso elimina o caso que trava: SSD esperando expert que não foi usado.
5. **Roteador de decisão = roteador do próprio MoE + RIVET** como rascunho especulativo lossless (regra de aceitação padrão), com orçamento de experts por camada vindo das estatísticas do roteador.
6. **Métrica de avaliação**: usar o desenho de "Which Quantization Should I Use?" (2601.14277v1) — PPL + throughput de prefill e decode + tamanho + tempo de quantização, e **forward-KL** como perda (BCJR-QAT), não só PPL.
7. **Recursos de treino**: sem compute grande, mire em LC-QAT (0,1–10% dos dados) e poda **sem** recuperação (FlexMoE).

## 4) Hype / não serve para este PC
- **TAOT-MoE** (1,43×, −74% comunicação) e **Pipeline MoE** (>1,75×, 90% de throughput): treinamento multi-nó/expert-parallel — inaplicáveis.
- **FORGE** (1,3–2,8×, 1.2–2.6× KV): exige datapath dedicado em SystemVerilog/HBM; e a perda de acurácia é declarada.
- **YouZhi** (2,69×/2,43×, Ascend + vLLM-Ascend) e **SMoES** (VLM): hardware/ecossistema alheio.
- **APoT** (76,6% top-1 ResNet-50): visão, 2019. **MoE++/GuiLoMo** exigem retreinar/arquitetura.- **Falsos positivos do tema**: "Affine Quantization" (1912.08047, teoria quântica) e "KLD-resampling" (1306.3172, filtros de partículas) não têm relação com quantização de LLM.
- **Checagem de aritmética** (não é número do material): 56,8 B × ~4 bit ≈ 28 GB, acima dos 23,7 GB de RAM — logo o SSD é obrigatório no caminho, e é DALI/AcceptMoE que decidem se isso travará ou não.

— claude-sonnet-5-5 via GhostCLI · entrada 10473 / saída 4553 tokens
