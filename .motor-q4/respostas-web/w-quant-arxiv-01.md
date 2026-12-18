<!-- modelo: claude-opus-5-5 -->
## 1) Técnicas do material, com os números citados

**MoE-específicas**
- **QuantMoE-Bench (2406.08155v2)**: granularidade MoE→linear; *shared experts* são acessados por todos os tokens → precisam mais bits que experts token-condicionados. Benchmark em 2 modelos MoE/6 tarefas, **sem números no resumo**.- **MoPEQ (2509.02512v1)**: bits por expert via **traço Hessianiano** (não frequência de ativação) + clustering; alocações de **2/3/4 bits**; "precisão competitiva com redução substancial de memória" (DeepSeek-VL2, MolmoE). Sem números.
- **GEMQ (2605.23078v1)**: programação linear global + **fine-tuning do roteador** após quantizar + quantização progressiva. "Reduz memória e acelera com degradação mínima". Código: `jndeng/GEMQ`.
- **NatScale (2610.20353v1)**: menor KL nativo→quantizado e maior concordância de top-token nas **9/9** configurações vs 5 baselines; menor PPL em **7/9**.
- **MatMoE (2611.01704v1)**: **Matryoshka MoE** (expert em várias precisões sob o mesmo orçamento), floor-and-compensation e bits **dinâmicos por routing score** para latência variável. Implementado **sobre llama.cpp em CPU e GPU**: **4,0%–18,3% mais acurácia** que SOTA estático.
**4 bits / microscaling**
- **MXFP4 p/ LLM Inference (2611.32873v1)**: receitas são dependentes de formato; **MXFP6 em ativações + MXFP4 em pesos** iguala/supera BF16 no Llama-3.1-8B; **Midmax** é calibration-free.
- **OAS+MBS (2603.08713v1)**: fecham o gap MXFP4↔NVFP4 de **~10% para <1%** com **6,2%** de overhead de GEMM.
- **Diagnóstico FP4 (2603.08747v1)**: em Qwen2.5 (0.5/7/14B), **up/down-projection do MLP dominam a sensibilidade**; gate e atenção sensíveis menos; blocos iniciais podem ser muito sensíveis em MXFP4.
- **PrefixQuant (2410.05265v2)**: outliers de token prefixados no KV; **+3,08/+2,85** pontos vs SpinQuant (W4A4KV4, Llama-3-8B), **2,74× prefill / 2,16× decode**, ~1 min p/ Llama-3-70B.
- **REAL-Q (2609.00049v2)**: gradiente por bloco de 128 colunas; em **W4A16** (LLaMA-3.1 8B/70B, **Qwen3 0.6B–32B**) corta **KL em ~49%**.
- **LieQ (2508.03332v2)**: bits uniformes *por camada*, misturando entre camadas → preserva kernels padrão, sem codebook; foco em **<8B**.- **OCGQuant (2609.00066v1)**: agrupamento outlier+companheiro; menor PPL WikiText-2 e melhor acurácia média, com prefill quase RTN e memória de decode igual a RTN.
- **Bit-by-Bit (2604.07888v1)**: QAT progressivo; **2,25 PPL WikiText2 em W2A2** e kernels próprios **até 11× BF16**.
## 2) O que "funciona de verdade"
**Atenção: esta parte 2 só traz resumos arXiv — não há r/LocalLLaMA, HN nem repositórios com issues.** Não há depoimento de usuário no material, então não posso reportar experiência prática. O único proxy é reprodutibilidade: **código existe** para PrefixQuant (`ChenMnZ/PrefixQuant`), decoupleQ (`bytedance/decoupleQ`), GEMQ, OCGQuant; **LieQ** diz "code will be available"; **MoPEQ, NatScale, QuantMoE-Bench, Bit-by-Bit** não citam código → tratar como alegações não verificáveis. Nenhum item mediu RAM de laptop ou offload SSD.

## 3) O que o zylos deve copiar/combinar
1. **Esqueleto: MatMoE** — é o único acima que roda em llama.cpp em CPU+GPU com bits dinâmicos por routing score; é exatamente o caso "SSD+RAM+GPU sem travar" (latência flutua, o bit-width acompanha).
2. **Alvo: W4A16 (REAL-Q)** e não W4A4: com 6 GB de VRAM e 3B ativos, o gargalo é memória, não FLOPs; e REAL-Q já cobre a família Qwen3 até 32B, o mais próximo do 35B-A3B.
3. **Alocação**: bits altos nos **experts (up/down)** e nos **shared experts** (QuantMoE-Bench), bits baixos em atenção/gate (2603.08747v1); cuidado com blocos iniciais.
4. **Diferencial do zylos**: usar o **roteador em BF16 + fine-tune pós-quantização** (GEMQ) — quantização desloca routing, e como o roteador é minúsculo, é o seguro mais barato; é também a peça do "modelo de decisão".
5. **Formato**: MXFP4 pesos + **MXFP6 ativações** e **Midmax** (sem calibração) — economiza o custo de calibrar em 23,7 GB de RAM.
6. **Kernels regulares (LieQ)** + KV4 com **PrefixQuant** para contexto longo; medir **KL e top-token agreement** como métrica primária (NatScale), não só PPL.
7. **Decompilador**: usar RAG com RETA-LLM (`RUC-GSAI/YuLan-IR`) para groundear reescrita de binários; rascunho especulativo = MatMoE em bits dinâmicos.

## 4) Hype / fora do nosso PC
- **QAT (Bit-by-Bit)**: exige treinamento e kernels W2A2 próprios — inviável em laptop; e o 11× vale em hardware suportado.
- **MXFP4/NVFP4 ganho de hardware**: 2603.08747v1 diz que são Blackwell/CDNA; a **RTX 3050 (Ampere) não tem** → só benefício de tamanho/banda, não de velocidade. Os "12% de área em tensor cores" (2603.08713v1) e "2× FP8" (2502.20586v3) não se aplicam.
- **MXAttention** (vídeo/difusão), **HAMP-LIC** (compressão de imagem, 4,85×/0,59% BD-rate), **YouZhi** (Ascend, concorrência 2,69×), **FE/AMX** (60× em Sapphire Rapids — i5-13420H não tem AMX), **1-bit estimation** (2202.13157v4), **ALOHA 2** e **LaFeAsO**: irrelevantes.
- **EEG 4-bit (2611.31436v1)**: só aproveitável a *ideia* de deixar primeira/última camada em FP8 (≤2,1% de storage) — domínio diferente, validar em LLM.

— claude-opus-5-5 via GhostCLI · entrada 9273 / saída 5433 tokens
