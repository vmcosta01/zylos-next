<!-- modelo: claude-sonnet-5-5 -->
## 1) Técnicas com número medido (só o que está no material)

**Poda/estrutural**
- **FlexMoE** (arXiv 2606.27866v2): poda "one-for-all" multi-orçamento; em Qwen2-57B-A14B retém **~99,8% do desempenho** cortando **50%** dos parâmetros de experts roteados, *sem* fine-tune de recuperação; um único fine-tune de orçamento médio transfere para orçamentos não vistos; kernel co-design permite troca de orçamento em runtime.- **MoE++** (2410.07348): experts de computação zero (zero/copy/constant) + gating residual; **1,1–2,1×** no forward dos experts (abstract truncado); deployment-friendly porque experts zero cabem em qualquer device.- **FORGE** (2610.16890): regeneração procedural de pesos, O(log² d) parâmetros de rotor, <1 MB de semente por camada; substituindo **30%** das camadas FFN: **1,3–2,8×** throughput, **1,10–1,15×** latência menor, KV cache **1,2–2,6×**; perde acurácia, controlada pela razão de substituição.

**Quantização**- **QuantMoE-Bench** (2406.08155v2): precisão fina por estrutura; experts compartilhados (todos os tokens) exigem mais bits que os roteados. 2 modelos MoE, 6 tarefas.
- **Scaling Law for QAT** (2505.14302): 268 experimentos; erro cai com tamanho, **sobe** com mais tokens e granularidade grossa; o gargalo W4A4 é outlier de ativação no **FC2**; mixed-precision equaliza peso/ativação.
- **PrefixQuant** (2410.05265): isola outliers por token via prefixo no KV cache, training-free (**~1 min** em Llama-3-70B); **+3,08/+2,85** pontos sobre SpinQuant (W4A4KV4, Llama-3-8B); **2,74×** prefill / **2,16×** decode.
- **LC-QAT** (2606.10531, código UniSVQ): 2-bit VQ-QAT batendo SOTA com **0,1–10%** dos dados de treino. **BCJR-QAT** (2605.10655): kernel Triton **6,57×** em GPU consumer; Llama-3.2-1B 2 bpw com forward-KL destilação: **−0,084 PPL** vs QTIP-PTQ (WikiText-2). **LSI** (2406.16299) + **Singular-value Diagonal Expansion** (2407.15508): compensação de erro por valores singulares aprendidos.
- **SpQt** (2511.04477): esparsidade de ativação executável em modelo quantizado — layout zigzag, distribuição equilibrada entre grupos de threads, detecção de não-zero fundida no kernel de normalização (zero launch extra); **integrada ao llama.cpp**, testada em **5 devices** (phone→desktop, Apple e NVIDIA), 4 formatos; base: **40–50%** dos pesos pulados sem retraining.

**Offload/especulativo**
- **DALI** (2602.03495): PC local; três falhas — atribuição estática (desequlíbrio CPU/GPU), prefetch impreciso, política de cache cega à carga. Greedy 0-1 em runtime, **Residual-Based Prefetching** por residual inter-camada, substituição workload-aware. (Abstract não traz números.)- **RIVET** (2612.01990): self-speculative training-free e **lossless**; hierarquia de 3 níveis (feedback do verifier pula camadas → estatísticas do roteador dão orçamento por camada → scores do roteador escolhem experts); **até 1,55×**, e mantém mais speedup quando batch cresce.
- **AcceptMoE** (2608.02989): seletor de experts no verifier com probabilidade de commitment auto-ajustável; **condiciona elegibilidade em residency de cache em vez de prever/prefetch**;

⚠️ resposta CORTADA no teto de max_tokens; aumente max_tokens se precisar do resto.

— claude-sonnet-5-5 via GhostCLI · entrada 10473 / saída 3500 tokens
