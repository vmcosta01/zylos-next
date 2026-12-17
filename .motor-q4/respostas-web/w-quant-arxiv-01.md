<!-- modelo: claude-opus-5-5 -->
## 1) Técnicas concretas que aparecem (com números da fonte)

**MoE + precisão mista por expert**
- **QuantMoE-Bench** (2406.08155v2): experts compartilhados (todos os tokens) e experts roteados precisam de *bits diferentes*; heurísticas de granularidade MoE→camada→linear. Sem número.- **MoPEQ** (2509.02512v1): bits por expert via **traço Hessiano** (não frequência de ativação), alocação em {2,3,4} bits em DeepSeek‑VL2/MolmoE; "precisão competitiva com ganho substancial de memória" — número não dado.- **NatScale** (2610.20353v1): melhor **KL nativo→quantizado** e maior concordância de top‑token em **9/9** configurações vs 5 baselines; menor PPL em 7/9.- **GEMQ** (2605.23078v1): programação linear global de importância + **fine-tuning do roteador** para o roteamento se adaptar aos experts quantizados (código: github.com/jndeng/GEMQ).
- **MatMoE** (2611.01704v1): Matryoshka (multi-precisão num mesmo checkpoint), bit dinâmico conforme score de roteamento sob orçamento de latência, **implementado sobre llama.cpp em CPU e GPU**, **+4,0% a +18,3%** de acurácia vs métodos estáticos.

**Formatos 4 bits / outliers**- **REAL‑Q** (2609.00049v2): PTQ alinhada à loss end‑to‑end, gradiente por bloco de **128 colunas** + janela deslizante; **~49% menos KL** vs SOTA em W4A16, testado em **Qwen3 0.6B–32B**.
- **2603.08747v1** (diagnóstico FP4 em **Qwen2.5** 0.5B/7B/14B): **up/down do MLP dominam a sensibilidade**; atenção é a menos sensível; blocos iniciais podem ser muito sensíveis em MXFP4.
- **PrefixQuant** (2410.05265v2): prefixar tokens outlier no KV cache, **sem treino (~

⚠️ resposta CORTADA no teto de max_tokens; aumente max_tokens se precisar do resto.

— claude-opus-5-5 via GhostCLI · entrada 9273 / saída 3500 tokens
