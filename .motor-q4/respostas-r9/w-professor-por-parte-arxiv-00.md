<!-- modelo: claude-sonnet-5-5 -->
## 1) Técnicas concretas com número (só o que está no material)

- **Switch Distillation** — *KD During Mid-Training Favors Reasoning over Factual Recall* (arXiv 2609.01532): destila só nos tokens em que o professor está confiante, usando a **entropia preditiva do professor como sinal de roteamento**, e cai em cross-entropy no resto. Resultado: **1,61–1,71× de raciocínio** e **1,13–1,19× de conhecimento/bom senso** vs. NTP padrão.
- **REDI** — *Harnessing Negative Signals* (2505.24850): SFT em traços positivos + refino usando também traços **negativos**, com objetivo estilo REINFORCE, que **superou DPO e SimPO**. **Qwen-REDI-1.5B com 131k traços do Open-R1 → 83,1% no MATH-500**, igualando DeepSeek-R1-Distill-Qwen-1.5B treinado com 800k dados proprietários.
- **YouZhi** (2606.05868): transição **GQA→MLA adaptativa por camada** (tamanhos FreqFold por camada) → **até 35% menos degradação de PPL** que baseline uniforme; YouZhi-7B **+12,3%** no benchmark financeiro médio e **2,69×** de concorrência máxima; 14B **+7,0%** e **2,43×** (vLLM-Ascend).
- **Reason Wide, Not Deep** (2608.07885): modo raciocínio custa **3–6× mais tokens de saída**; *skills* compiladas em linguagem natural no system prompt recuperam **55%–100%+** da lacuna no GPT-5.4-mini, **superando** o modo raciocínio em 2 de 4 benchmarks, com **2,7–6× menos tokens de saída** e zero tokens de raciocínio.
- **SpatialTraceGen** (2511.00054): verificador automático de cada passo → **+17%** de qualidade média dos traços e **−40%+** de variância (CLEVR-Humans).
- **Valley of Code Reasoning** (2510.06101): desempenho **cai antes de subir** em ordem mais rápida que log-linear conforme os dados crescem; em baixo/médio-baixo regime, questões **fáceis** rendem mais que difíceis; e a **corretude** dos dados de treino **não fez diferença**.
- **MuMath-Code** (2405.07551): two-stage CoT → code-nested; 7B **83,8 GSM8K / 52,4 MATH**, 70B **90,7 / 55,1**.
- **WAM-Policy** (2611.24011): aluno por auto-destilação on-policy mantém **76,7% amostrando 14× mais rápido**; RL + M-OPD multi-professor sobe a **85,0%**.- **FBI-LLM** (2407.07093, repo `LiqunMa/FBI-LLM`): **AD loss** treina LLM 100% binarizado do zero (130M/1,3B/7B) com PPL/tarefas "competitivos" — **sem número reportado**; e o peso pré-trecho **não é necessário**.
- **Sem números, só afirmação**: HPD (2604.20244, `zwhong714/…`) — forward+reverse KL com on-policy aproximado; DistillLens (2602.13567, `manishdhakal/…`) — Logit Lens + divergência simétrica; MTKD-RL (2502.18510) — agente RL dando pesos aos professores; Knowledge Purification multi-professor (2602.01064) — "métodos baseados em **router** generalizam com robustez"; BSD (2610.26397, `TUMLegalTech/…`) — professor só gera texto, funciona com **tokenizadores diferentes e APIs fechadas**.
## 2) O que funciona de verdade (e o que falhou)

Este lote (parte 1) contém **apenas resumos de arXiv** — não há repositórios, posts do r/LocalLLaMA nem comentários do HN no material recebido. Logo não posso relatar experiência de usuários; o mais próximo de "falhou" são resultados negativos dentro dos próprios papers:- **CV-OPD** (2610.13264): destilado on-policy **acerta mesmo com as regiões visuais mascaradas/ruído** — a destilação ensinou **atalho**, não uso de evidência.
- **2609.01532**: forward-KL no **mid-training desacelera** a aquisição de conhecimento factual, embora melhore raciocínio.- **2510.06101**: há um **vale** — dados pouco antes de renderem.
- **2504.09762**: posição contrária a tratar tokens intermediários como "traces de raciocínio".

## 3) O que o zylos deve copiar/combinar

- **Roteador = gate de entropia, não RL**: usar a *Switch Distillation* (2609.01532) como roteador de decisão em nível de token é barato e já tem número. Só depois emular MTKD-RL (2502.18510) para peso entre professores.
- **Destilar quantizando, não arredondando**: o AD loss do FBI-LLM mostra que a distilação autoregressiva recupera perda agressiva de precisão — é o caminho para o "~4 bits melhor que todos", e casa com a ideia de **reescrever o arquivo do modelo**.
- **Corpus pequeno + negativos**: receita REDI (131k > 800k) permite treinar em escala viável, e o achado de 2510.06101 (**comece por questões fáceis**) define a currículum.
- **Memória**: YouZhi (camada-a-camada GQA→MLA, −35% de degradação de PPL) é a peça certa para repartir KV cache/expertos frios entre 6 GB de VRAM e 23,7 GB de RAM.
- **Rascunho especulativo**: usar *skills* compiladas (2608.07885) como "esqueleto" do rascunho corta 2,7–6× os tokens; e BSD (2610.26397) permite professor com outro tokenizador/API.- **Decompilador**: verificador do SpatialTraceGen (+17%/−40%) como gate de qualidade da saída, com MuMath-Code-style two-stage.

## 4) Hype / fora do nosso PC

- **CV-OPD, WAM-Policy, SpatialTraceGen** são visão/robótica — inaplicáveis.
- **MTKD-RL, GVPO++ e treinar o MoE ~35B com professores** exigem GPU/cluster: inviável em 6 GB de VRAM; só com dataset mínimo ou aluguel.
- **Binarização total** é estágio extremo e, aqui, "competitivo" veio sem número.
- **FastSpec** (2006.14147) é GAN gerando gadgets Spectre (dataset de 1M+), **não um decompilador**; **ZeroLeak** é patch de side-channel ("poucos centavos por vulnerabilidade") — tangencial.
- **AIRCC-Clim, códigos de Reed–Solomon, decodificadores polares/LUT, cognitive flow**: ruído do lote.
- Ressalva: vários IDs do lote trazem datas futuras (26xx) e sem métrica reproduzível — trate como baixa confiança. Nenhum item mede **tok/s, KLD ou RAM** em hardware local, então não há base aqui para prometer velocidade no i5-13420H.

— claude-sonnet-5-5 via GhostCLI · entrada 10208 / saída 5798 tokens
