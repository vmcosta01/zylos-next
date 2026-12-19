<!-- modelo: claude-fable-5.2 -->
## 1) Técnicas concretas no material (só resumos arXiv — sem números de usuários)

**Aviso de fonte:** a parte 2 contém apenas abstracts de arXiv. Não há posts do r/LocalLLaMA, nem HN, nem KLD, nem tokens/s, nem medição de RAM/VRAM. Os únicos links de código são `github.com/jndeng/GEMQ` e `github.com/Liar406/Gui-LoMo.git`. Não vou inventar números de usuários.- **RIVET** (self-speculative para MoE, training-free e *lossless*): **até 1,55×** sobre decodificação autoregressiva MoE normal; mantém fração maior do speedup de batch-1 quando o batch cresce. Hierarquia de 3 níveis: feedback do verificador histórico → pula FFNs de baixo impacto em rodadas posteriores; estatísticas do roteador → orçamento de experts por camada; scores do roteador → escolhem os experts ativos. Verificação pela regra especulativa padrão preserva a distribuição.
- **FlexMoE** (2606.27866): um modelo para todos os orçamentos; **~99,8% do desempenho base cortando 50% dos parâmetros de experts roteados no Qwen2-57B-A14B** sem recovery fine-tune; **kernel co-design permite troca de orçamento em runtime**.
- **Neural Organ Transplantation / NOT** (2601.13580): camadas contíguas ("donor organs") como checkpoints reutilizáveis; em GPT-2/TinyLlama/GPT-OSS (124M–20B) **melhoria de uma ordem de grandeza em perplexidade sobre LoRA**, treinando mais rápido; posição inicial cedo é ótima; **só decoder-only** (encoder-base degradou).
- **SPRI** (2606.16456): upcycling MoE com resíduos de SVD nos FFNs; **+2,58 BLEU / +3,32 COMET** sobre dense fine-tuned e **+3,39 BLEU / +4,34 COMET** sobre o melhor baseline de upcycling (CoVoST2, 15 direções).
- **TAOT-MoE** (2608.03676): **1,43×** em *treinamento* MoE multi-node; **até 74%** menos custo de comunicação ponderada.
- **HAMP-LIC** (2608.12239): PTQ Hessian-aware; **4,85× de compressão com 0,59% de perda BD-rate** (é compressão de *imagem*).
- **Sem número publicado no abstract:** GEMQ (2605.23078 — importância global via programação linear + fine-tune do roteador), MoPEQ (2509.02512 — bits por expert via traço de Hessiano, estudo em **2, 3 e 4 bits**), QuantMoE-Bench (2406.08155 — experts compartilhados, ativados por todo token, **pedem mais precisão**), DPSL (2510.01185), GuiLoMo, OLED-MoE (abstract truncado, sem número).
## 2) O que se sustenta vs. o que falha

Sustentável: RIVET (lossless por construção + código implícito de regra padrão), FlexMoE (número específico e reprodutível), GEMQ/GuiLoMo (código público). Falha/limite declarado: **prefetch intra-iteração camada-a-camada "degenera em carregamento sob demanda com alta latência"** (crítica de OLED-MoE); NOT falha em arquiteturas encoder; TAOT-MoE só em multi-node.
## 3) O que o zylos deve copiar/combinar

- **Rascunho especulativo = RIVET**, literalmente: como ~3B ativos, o rascunho deve usar os próprios *scores do roteador* como draft e o modelo completo como verificador — sem treinar draft model.
- **Quantização por expert = GEMQ + MoPEQ + QuantMoE-Bench**: bits maiores para experts compartilhados, menores para roteados; usar o traço de Hessiano em vez de frequência de ativação (MoPEQ) e o ajuste do roteador pós-quantização (GEMQ).
- **Multi-orçamento = FlexMoE**: um arquivo só, com máscaras de vários cortes e troca de orçamento em runtime — é exatamente "SSD + RAM + GPU juntos" e muda de regime conforme a carga.
- **Offload = OLED-MoE**, invertendo o alvo: **retenção entre iterações guiada por confiança** e execução CPU-GPU cooperativa, em vez de prever camada a camada. O roteador MoE já é o preditor de reuse, de graça.
- **"Descompilador" do arquivo**: o mapa expert→offset + tabela de importância é justamente o artefato que GEMQ/FlexMoE/MoPEQ produzem; NOT mostra que blocos contíguanos são a unidade transplantável. Isso dá abrir/reescrever o modelo com base em sensibilidade medida.
- **Decompile de binários: nenhum material cobre.** O mais próximo é HAMP-LIC (sensibilidade → alocação de bits) e NOT. Não prometa isso como diferencial.## 4) Hype / o que não serve no i5-13420H + 6 GB

- **TAOT-MoE**: treinamento multi-node; nosso caso é 1 nó, inferência.
- **SPRI, DPSL, GuiLoMo**: exigem treino com GPU; o alvo é servir um modelo já ~4-bit.
- **HAMP-LIC**: a técnica de bits mistos por bloco serve, os números (BD-rate) não.
- **OLED-MoE**: alvo é dLLM difusor; pegue só a ideia de retenção por confiança.
- **Ruído da busca**: névoa (2012.04128), rim (2012.03787), Depth Anything (2505.10565), reconstrução 3D (1902.06729), Phi-depth (1208.1981), DOF (1302.3900), Jacobson-Bourbaki (0707.3756) — nada a ver; a consulta "cirurgia/depth" colidiu.
- Nenhuma fonte mede RAM/VRAM/tokens/s. A conta de que ~56,8 B em ~4 bits passam de 6 GB de VRAM é nossa, não do material. E "melhor que todas as existentes" não é demonstrável com esta parte 2 — falta benchmark próprio em batch=1, que é onde RIVET mede speedup.

— claude-fable-5.2 via GhostCLI · entrada 6377 / saída 4246 tokens
