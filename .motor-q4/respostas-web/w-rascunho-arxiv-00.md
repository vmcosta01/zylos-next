<!-- modelo: claude-fable-5.2 -->
## 1) Técnicas concretas com números (só o que está no material)- **RIVET (arXiv 2612.01990)** — *self-speculative* **lossless** para MoE, hierarquia de 3 níveis: feedback do verificador pula camadas FFN de baixo impacto; estatísticas do **roteador** definem orçamento de experts por camada; escores do roteador escolhem experts ativos. **Até 1,55×** vs. decodificação MoE comum, e mantém mais da vantagem de batch-1 quando o batch cresce.
- **AcceptMoE (2608.02989)** — seletor de experts no lado do **verificador**, com probabilidade de compromisso offline e **conjunto automático** (sem orçamento fixo); sob *offloading* decide por **residência de cache** em vez de prefetch. **90,63% vs 90,90%** do EAGLE-3 com roteamento natural; poda residency-aware custa **−0,27 ponto**; **1,290×** de throughput no SGLang (batch 1).- **Hybrid Spark (2611.05611)** — dois rascunhadores por passo (modelo + n-gram) com "preço por token verificado": **1,10–1,62×** em edição de código (batch 4), **1,04–1,27×** (batch 128), **0,97–1,01×** em chat a temp 0 (vLLM).
- **Prompt-Based SD p/ GEC (2612.01605)** — rascunhar do próprio prompt dá **12,24×** em batch 1; o rascunhador externo foi **mais lento que AR em 53 de 60** configurações; **PAN-SD** (empate por alinhamento ao fonte) melhora a aceitação em **todas** as configurações, custo zero. Código e modelos liberados.
- **ANPD (2404.08698)** — n-gram adaptativo, *lossless*, sem retraining nem VRAM extra: **até 3,67×** em LLaMA e variantes.
- **DFlash (2602.06036)** — rascunhador de difusão em blocos, um forward, condicionado a features do alvo: **>6×** lossless, **2,5×** mais que EAGLE-3.- **FlexMoE (2606.27866)** — família multi-orçamento "um-para-todos": Qwen2-57B-A14B mantém **~99,8%** com **50%** dos parâmetros de experts podados, sem fine-tune de recuperação; troca de orçamento em runtime.- **Component-Aware (2605.01106)** — α=0,68 (k=2) em híbridos paralelos vs **0,038** nos sequenciais (**18×** de gap); e a **razão de degradação de PPL** prevê viabilidade especulativa de graça (3,15× → α=0,37; 81.96× → α=0,019).
- **Extras**: tutorial SD (2503.00491) cita **2–4×** típico; controle de estilo por n-gram (2601.16224) só funciona num regime estreito (−24,7% estilo / −51,4% PPL, λ=0,1, TinyLlama-1.1B); n-grams explicam **79%/68%** dos top-1 (2407.12034); memória n-gram de **2 bits** corta KL em **41–63%** e 203→51 GB (2610.21810). SSD de segurança (2508.17739) usa um modelo pequeno como segundo "rascunhador" e alterna esquema por *match ratio*.
## 2) O que funciona "de verdade"

**Aviso honesto:** este bloco é só resumo de arXiv — não há issue de GitHub, thread do r/LocalLLaMA nem HN. Não vou fabricar depoimento de usuário. O que o material mesmo oferece como evidência de campo: (a) rascunhador externo **perde para AR em 53/60** configurações (2612.01605); (b) o ganho **some em chat** (0,97–1,01×, 2611.05611); (c) o que se sustenta em vários papers é rascunho **sem custo de memória** (n-gram: 3,67× e 12,24×) + **verificação lossless** (RIVET, ANPD, GEC); (d) "esperto" nem sempre vence: LayerSkip genérico bate a estratégia component-aware em **12×** (2605.01106).

## 3) O que o zylos deve copiar/combinar1. **Eixos de roteador já medidos** — usar o roteador como *fonte* do rascunho (escores → experts, orçamento por camada), exatamente o desenho do RIVET, e a **escolha automática do conjunto de experts** do AcceptMoE. É o par natural para "modelo de decisão" já previsto no projeto.
2. **Residência de cache como critério** — AcceptMoE prova que, sob offloading, decidir por *o que já está residente* supera prefetch. No i5-13420H com 6 GB de VRAM e experts em RAM/SSD, **tráfego de peso é o gargalo**; essa é a ideia mais valiosa do lote.
3. **Camada gratuita: n-gram/PAN-SD** — para a tarefa de "decompilar"/reescrever binários (saída que reaproveita spans da entrada), rascunho do prompt é o caso de maior ganho medido (12,24×) e não consome RAM/VRAM. Combinar com ANPD (3,67×, plug-and-play).
4. **Aceitação padrão** = lossless: permite alegar "melhor que as existentes" sem regredir qualidade (2612.01990; 2612.01605).5. **Teste barato antes de construir** — a razão de PPL de 2605.01106 serve como filtro offline para decidir se o rascunho do zylos vale a pena.
6. **FlexMoE** para o "um modelo, vários orçamentos": treinar uma vez e alternar qualidade/velocidade em runtime é o que faz sentido numa máquina única.

## 4) Hype / não serve para este PC

- Números em **batch 4/128** e em vLLM/SGLang (2611.05611, 2608.02989) não transferem para batch 1 em Windows.
- **DFlash >6×**: exige treinar rascunhador de difusão; fora de orçamento aqui.
- **5× do SpecDec original (2203.16487)**: seq2seq de 2022; o próprio tutorial (2503.00491) coloca o realista em 2–4×.
- **ELIAS (2612.13901)**: edge-nuvem; não há nuvem. Resumo já vem truncado, sem números.
- **203→51 GB (2610.21810)**: escala incompatível, mas o formato (código curto + escala local, registros decodáveis individualmente) é analogia útil para ler/reescrever partes de um arquivo sem carregar tudo.
- **EAGLE de galáxias (1706.09899)** é falso positivo por homonímia — descartar.
- Higiene de dados: o JSON repete os mesmos resumos 2–3×; deduplicar antes de virar base.

— claude-fable-5.2 via GhostCLI · entrada 10526 / saída 5588 tokens
