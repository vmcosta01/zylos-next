<!-- modelo: claude-sonnet-5-5 -->
## 1) Técnicas concretas e números medidos

- **PowerInfer — "activation locality" (neuron/folga quentes na GPU, frias na CPU + predictors adaptativos)**: média 13,20 tok/s, pico 29,08 tok/s, até 11,69× llama.cpp e só 18% abaixo de A100 (Tiiny-AI/PowerInfer, abstract). O número mais relevante pra nós está na tabela do **SJTU-IPADS/Bamboo**: híbrido i7-13700(8T)+RTX 2080Ti 11GB = **33,50 tok/s vs 7,64 do llama.cpp (4,38×)**; em GPU cheia (4090) a vantagem cai para 1,58× (92,46 vs 58,34).
- **KTransformers**: com 671B Q4_K_M em 14GB VRAM + 382GB DRAM, prefill 10,31 → 74,36 (2 sockets) → **286,55 tok/s** com kernel MoE baseado em AMX, e **286,55/10,31 = 27,79×**; decode 4,51 → 13,69 (3,03×) usando "selectively using 6 experts" (README de Arthur1200289/ktransformers). Também: injeção de um módulo reduziu VRAM do DeepSeekV2 de 21G→11G; 126 tok/s de prefill 2K + 13,6 tok/s gerando com llamafile+Marlin.
- **Cache de prefixo** (report 2×5070Ti/499GiB): pedido repetido 2,0s vs 11,2s na primeira; 1 GPU 1 socket 6,0s vs 32,5s.
- **Leitura de experts sob demanda do NVMe** (mesmo report, teste 251 GiB): funciona, mas 1 socket custa 24,5 tok/s vs 59,0 tok/s com 2 GPUs.
- **Qualificação por NLL**: NLL servido 0,7149 vs referência 0,7185, delta −0,0037 (SE 0,0042) — placement/quant não degradou.
- **Esparsidade treinada**: Bamboo mantém PPL 6,484 em 100% e 6,497 em top-k 12%; TurboSparse atinge ~90% de esparsidade por US$0,1M, Mixtral-level com só 4B ativos; PowerInfer-2 faz 11,68 tok/s em celular, até 22× (Tiiny-AI/PowerInfer).
- **Guardas de memória** (andreasgru/ds41-flash-hybrid): preflight de RAM disponível, parada em 60 GiB globais, 2 GiB por NUMA e **1 GiB de crescimento de swap**.
- **Windows**: ktransformers-win-builder empacota KTransformers via Docker/containers Windows; exige 40GB livres, imagem ~30GB, flashes de flash-attn e triton-windows.
## 2) O que funciona de verdade vs o que falhou

- Funciona (números de mantenedor, não de usuário): híbrido CPU/GPU quando a VRAM estrangula — 4,38× (Bamboo); cache de prefixo — 5×+ (report); KTransformers em prefill de MoE (27,79×).
- Falha/não testado: **ds41-flash-hybrid** declara "18 offline real-input tests passed" mas "native rebuilding, GPU execution, server startup and full workload acceptance remain untested", e a carga histórica completa "failed five performance gates"; naquela receita "HiCache and speculation stay disabled". O próprio report avisa que o **fallback SM89 não foi testado** com a receita.
- AMX do KTransformers só saía em binário preview ("available only in preview binary distribution"), não open source.
- Atraso de startup de 298–1032s (report) é o custo escondido do JIT/CUTLASS.
- Aviso: **não há material de Reddit/HN/arXiv neste lote**, só GitHub — logo "o que usuários relatam" aqui é, na prática, autos-relato de maintainers.
## 3) O que o zylos deve copiar

1. **Arquitetura hot/cold tipo PowerInfer, mas em nível de expert** (não neurônio): densos + experts quentes residentes nos 6GB da 3050; experts frios computados no CPU a partir de RAM pinned, com prefetch do NVMe. Bamboo prova que o ganho é máximo exatamente quando a VRAM é o limite — nosso caso.
2. **Cache LRU de experts com contagem** e orçamento dinâmico: o report mostra throughput variando por workload (chinês 53,6 vs Python 42,3 tok/s) porque a fatia no CPU muda; o roteador do zylos deve ler esse sinal e realocar threads/VRAM antes de travar.
3. **Prefill é o gargalo**: copiar a lição do KTransformers (uso seletivo de experts no prefill) e o knob "prefill chunk 16,384 / streaming threshold 1,024" do ds41.
4. **Cache de prefixo persistente** — custo quase zero, maior ganho medido da lista.
5. **Portão de qualidade por NLL/KLD** contra a referência antes de dizer "melhor que todas as existitive": é a única métrica do material que separa quant ruim de quant barato.
6. **Governor de memória estilo ds41**, adaptado (parar crescimento de swap em ~1 GiB; reservar folga p/ Windows) — é o que dá "sem travar".
7. **Roteador/rascunho**: o par SmallThinker-21BA3B + 4BA0.6B é o pattern alvo/draft em device. Mas note: ds41 mantém speculation **desligada** — não há número no material provando ganho.
8. **Contêiner próprio**: o caminho GGUF "pack (e.g. IQ2_XXS) para 64–128GB" e o drop-in com `config.json` byte-idêntico do `1214` mostram o alvo natural do "decompilador"; fazer em Rust evita a dor documentada do win-builder (30GB de imagem, MSVC, DLL load failed).

## 4) Hype / inútil para este PC

- Checkpoint MXFP4 de 476 GiB, 512GB de RAM, 2×16GB SM120, 2×EPYC, 1M de tokens (292,9s) — fora de escala.
- Todos os números com **AMX**: i5-13420H não tem AMX.
- Tiiny AI Pocket Lab "20 tok/s" (CES) e vídeos Gradio: marketing.
- NIAH 1M a 92,88% do InternLM: irrelevante com 6GB.
- Bamboo/contaminação: GSM8K 0,99 no detector — alerta de que benchmark único engana.
- Forks de 2–6 stars (haozixu, YuMJie, seanslab, AIAnytime): ruído, sem medição própria.

— claude-sonnet-5-5 via GhostCLI · entrada 15072 / saída 4558 tokens
