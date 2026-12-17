<!-- modelo: claude-fable-5.2 -->
## 1) Técnicas e números (só arXiv; o payload "parte 2" não traz GitHub/reddit)

- **PowerInfer** (2312.12456v2): localidade — neurons "quentes" na GPU, "frios" calculados na CPU; até **11,69× vs llama.cpp**; OPT‑30B a **82%** do rate de um A100 numa RTX 4090.
- **PowerInfer‑2** (2406.06282v3): unidade = *neuron cluster*, cache segmentado; **até 27,8×**; 47 B num smartphone a **11,68 tok/s**.
- **Turbo Sparse** (2406.05955v2): ativação **dReLU** + mistura de treino; Mixtral com **4,3 B ativados/iteração**, **2–5× de speedup de decodificação**, **11 tok/s** no celular.
- **HybriMoE** (2504.05897v1): agendamento intra‑camada dinâmico + prefetch inter‑camada guiado por impacto + cache por score; **1,33× prefill**, **1,70×** no estágio seguinte (frase truncada).
- **InplaceKVCache/WriteScope** (2609.14507v1): residências de byte fixadas na escrita, layout de 4 regiões, modelo roofline para a fatia CPU; ≥8K: **1,5–2,5× (A100)**, **1,4–1,7× (V100)**; testa **Qwen3‑30B‑A3B**.- **KTransformers‑FineTune** (2612.13730v2): co‑cômputo CPU‑GPU em vez de mover peso; **2,5–21,2×** sobre offload, 16 K de contexto. Resultado negativo importante: expert na CPU com PyTorch/oneDNN é **pior** que offload (conflito de layout + desbalanceamento de threads).
- **Ostinato** (2611.11533v2): pool **estático multi‑camada** reusado em todo forward; **~85%** das rotas de DeepSeek‑V4‑Flash residem; **3,3–5,5 tokens** por expert frio; esperas de tool‑turn **2,5–6,6×** menores, sessões **1,36–3,83×** (1,30–1,94× mesmo com baselines alinhadas).
- **FluxMoE** (2604.02715v3): *expert paging* + PagedTensor + compressão **sem perda** na VRAM; **7,2×** throughput e **−79,0% TPOT** (Claude Fable 5.2‑4.5, 8×H20); **4,3×** KTransformers e **−29,1% TPOT** (Mixtral, 2×L40S).
- **Intel GPU hand‑off** (2612.10247v1): mailbox device‑side só funciona com palavra de conclusão em memória do device — **10 μs** por ida/volta, **2.132.000** round trips verificados; no caminho host, **8 ms/token** desaparece; atomic loads em host memory perderam **76–84%** das atualizações; cada fase GPU deixa o próximo passo CPU **30–40%** mais lento (uncore cai **2,2→1,4 GHz**).
- **SmallThinker** (2507.20984v2): **router pré‑atenção** que faz prefetch de experts do storage durante a atenção; NoPE‑RoPE para cortar KV; 4B‑A0.6B / 21B‑A3B, Q4_0.
- **CoreInfer** (2410.18311v1): neurons‑core **por sentença**, sem MLP, decididos no prefill (sem número no resumo). **TMA‑NM** (2606.24322v1): 68% de sucesso de laundering vs **0%**. **Cascade**: sharding na dimensão de sequência (sem número no trecho).
## 2) O que "funciona de verdade" segundo o materialSem posts/repositórios no payload, a evidência prática mais útil é **negativa e crítica**: Ostinato afirma que llama.cpp e KTransformers copiam **dezenas de GB por PCIe por turno** ou deixam experts residentes ociosos; KT‑FT mostra que "expert na CPU com stack de produção" **piora** em vez de ajudar; o paper da Intel mostra que o hand‑off device‑side **quebra fora de NVIDIA**. O que se sustenta: localidade hot/cold (PowerInfer), resident pool estático (Ostinato), prefetch sobre storage (SmallThinker).

## 3) O que o zylos deve copiar/combinar

1. **Pool estático cross‑layer** de experts quentes dimensionado a ~4 GB da VRAM (Ostinato+PowerInfer), resto **pinned** na DDR5 — evita o copy‑per‑turno que Ostinato denuncia.
2. **Prefetch guiado pelo router pré‑atenção** (SmallThinker) + prefetch inter‑camada por impacto (HybriMoE) na caminho NVMe. Isso é obrigatório: 56,8 B a 4 bits ≈ **28 GB** (estimativa a partir dos números dados) vs 23,7 GB RAM + 6 GB VRAM — nada cabe sem streaming.
3. **Residência fixa na escrita + layout de 4 regiões** (InplaceKVCache): em Rust vira mmap zero‑copy do arquivo, e balanceamento CPU/GPU passa a ser **só agendamento**.
4. **Co‑cômputo na CPU** (KT‑FT) com layout-aware/kernel próprio, nunca offload ingênuo; **um grafo de decode único** com hand‑off de ~10 μs (Intel) e atenção ao *drop* de unclock em laptop (30–40%).
5. **Rascunho especulativo + roteador**: usar CoreInfer (decidir por sentença, não por token) para o modo agente/tool‑turn que Ostinato mede; e **granularidade de expert como página** (FluxMoE) para o "decompilador" reescrever o arquivo por página, com compressão sem perda na parte residente.
6. Se houver retreino: **dReLU/Turbo Sparse** dá 2–5× na decodificação e bate o alvo de ~3 B ativos.

## 4) Hype / não serve aqui

- **SMPC/Cascade** e **TMA‑NM**: não são offload (só interest em memória de agente).
- Números de **8×H20, 2×L40S, A100/V100, 8×/2×GPU**: 7,2×, 4,3×, 21,2× não transferem para 6 GB de VRAM em notebook.
- **Fine‑tuning** (KT‑FT, 16 K ctx) fora de alcance em 6 GB; copiar só a inferência.
- Orçamentos de VRAM de 24–32 GB (Intel B60, WriteScope): qualquer baseline que pressuponha residency total está descartado; e nenhum desses números foi medido em RTX 3050 + DDR5, onde o **PCIe é o gargalo compartilhado** (tese de KT‑FT).

— claude-fable-5.2 via GhostCLI · entrada 5168 / saída 5533 tokens
