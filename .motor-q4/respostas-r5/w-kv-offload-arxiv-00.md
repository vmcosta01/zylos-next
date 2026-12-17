<!-- modelo: claude-fable-5.2 -->
# 1) Técnicas e ideias concretas (com números do material)- **PolyKV** (arXiv:2604.24971): KV pool compartilhado com compressão **assimétrica** — chaves em **int8/q8_0** para estabilidade do softmax, valores em **3 bits** (TurboQuant: rotação FWHT + Lloyd-Max). **2,91x** de razão estável; em Llama-3-8B com 15 agentes/4K tokens, **19,8 GB → 0,45 GB (-97,7%)** com **+0,57% de PPL** e BERTScore F1 **0,928**; a delta de PPL vira **-0,26%** a 1.851 tokens coerentes.- **NOSA/NOSI** (2510.13602v3): sparse attention **treinada nativamente para offload**, com volume de transferência CPU↔GPU explicitamente limitado. Decodificação: **5,04x** vs FullAttn, **1,92x** vs InfLLMv2, **1,83x** vs ShadowKV. Código em `github.com/thunlp/NOSA`.
- **ScoutAttention** (2603.27138): atenção esparsa por blocos em colaboração GPU-CPU + **pré-cômputation antecipada uma camada à frente** no CPU, com recall periódico assíncrono. Precisão dentro de **2,4%** do baseline e **2,1x** de speedup sobre métodos de offload existentes.
- **TriMoE** (2603.01058): MoE offload mapeando especialistas **quentes/mornos/frios** entre GPU, CPU (AMX) e DIMM-NDP, com escalonamento "bottleneck-aware" e relayout preditivo — **até 2,83x** de speedup.
- **HGCA** (2507.03153): denso no GPU (KV recente) + esparso no CPU (KV saliente), fusão por **log-sum-exp**, esparsificação por head, **sem retreinar**, em "commodity GPU".
- **ReST-KV** (2605.08840): eviction com reconstrução de saída por camada + suavização espaço-temporal: **+2,58% LongBench**, **+15,2% RULER**, **10,61x** de redução de latência de decodificação em 128k.
- **"Make Each Token Count"** (2605.09649v2): eviction **aprendida e global** (portões de retenção + projeção de score compartilhada) — evictar pode *melhorar* a geração, não só aproximar. Sem números no resumo.
- **SSD**: **Tutti** (2605.03375) — object store GPU-centric, **GPU io_uring**, I/O slack-aware, CPU fora do caminho crítico, integrado ao vLLM; **Saria** (2610.31169) — admissão seletiva + reload coordenado DRAM/SSD com pacing, sobre LMCache MP; **Gandalf** (2610.30791) — prioriza admission de KV de full-attention: **+7,3x de vida do SSD** com hit rate preservado. Todos sem números no texto disponível (resumos truncados).- **TURNIP** (2405.16283v3): grafo de dependências + runtime não-determinístico que escolhe a ordem de execução para **nunca bloquear** numa transferência.

# 2) O que "funciona de verdade" — aviso honesto

O JSON contém **apenas resumos de arXiv**; não há repositórios, nem r/LocalLLaMA, nem HN. Logo **não há relatório de usuário** e eu não vou fabricar. O que dá para afirmar como "implementado" (não como comprovado em campo): **Tutti→vLLM**, **NOSA→código liberado**, **HGCA sem retreino**, **Saria→LMCache MP**. Nenhum deles mediu Qwen, MoE de 56B, GGUF, KLD ou Windows.
# 3) O que o zylos deve copiar/combinar1. **TriMoE como esqueleto** (é o único paper de *MoE offload*): hot em VRAM, warm em RAM, cold em NVMe, com escalonamento bottleneck-aware. Só que trocando AMX/NDP por **CPU puro** — o i5-13420H tem banda baixa, então o gate de admissão precisa ser *conservador*.
2. **PolyKV assimétrico + NOSA**: KV int8-chave/3-bit-valor reduz o KV ~3x, o que é o que libera espaço no NVMe para os experts; NOSA garante que a transferência não vire gargalo. Combinar compressão de KV com *routing* de experts é a lacuna que ninguém no material cobre — aí está a vantagem real.
3. **ScoutAttention** (layer-ahead) é a ideia certa para CPU fraco: antecipa o cálculo de attention no CPU uma camada antes, escondendo o atraso atrás da decodificação da GPU.
4. **Gandalf + Saria** para não matar o SSD: gating por tipo de atenção + persistência seletiva.
5. **TURNIP** é o modelo conceitual para "não travar": nunca bloquear; sempre agendar.
6. **ReST-KV/"Make Each Token Count"**: eviction aprendida é barata e dá ganho de qualidade, não só de memória.

**Gaps que este material não cobre nada**: roteador de decisão, rascunho especulativo, e "decompilador". Precisamos de uma segunda coleta específica nesses temas.

# 4) Hype / fora do nosso PC
- **Elastic-Cache** (2510.14973): é para **LLMs de difusão** (LLaDA) — inaplicável a Qwen autoregressivo.
- **TriMoE** exige **AMX** (Xeon) e **DIMM-NDP/CXL**: hardware que não existe no i5-13420H. Copiar a política, não a arquitetura.
- **Tutti/GDS**: GDS depende de stack NVIDIA/Linux; em Windows 11 + RTX 3050 Laptop é aposta frágil. Prefira SSD puro com I/O em lote.
- **PolyKV com 15 agentes**: sobredimensionado; use só a compressão.
- **Fora do tema** (ruído do corpus): MapReduce regression (1303.3632), FPGA RISC-V (2610.39570), controle estocástico de offload (1802.10011).

— claude-fable-5.2 via GhostCLI · entrada 5823 / saída 3355 tokens
