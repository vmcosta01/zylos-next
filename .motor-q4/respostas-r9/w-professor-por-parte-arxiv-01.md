<!-- modelo: claude-opus-5-5 -->
## 0) Aviso de cobertura (importante)
Este JSON (parte 2/2) só contém resumos de arXiv. **Não há** repositórios GitHub, posts do r/LocalLLaMA, HN, nem medições de tok/s, KLD, PPL ou RAM para inferência 4-bit de MoE. Nada aqui fala de mmap/offload SSD+RAM+GPU nem de "decompilar binários". Logo, os pontos 1 e 2 ficam restritos ao que os abstracts efetivamente dizem.

## 1) Técnicas com número (só as do material)
- **ArmoRM** (2406.12845): reward model multi-objetivo + **gating MLP raso** sobre Llama-3 8B que escolhe o objetivo certo por contexto; "state-of-the-art no RewardBench" (o abstract não dá o número).
- **LLM-as-a-Personalized-Judge** (2406.11657): personas diretas são pouco fiáveis; com **verbal uncertainty estimation**, concordância **>80%** nas amostras de alta confiança em tarefas binárias.
- **Inside the Unfair Judge** (2607.11871): 7 juízes, 7 vieses, 9 benchmarks; steered na subespação de viés o score move nas duas direções; direções aleatórias de norma igual movem **uma ordem de magnitude menos**; uma **projeção linear** prevê falhas em 3 benchmarks não vistos.
- **Pinned and Still Unstable** (2609.33044v2): mesmo judge a temperature 0 e versão fixa muda veredito: **~5% flip médio, ~40% nos itens disputados**, variação de **0,13% a ~10%**; Kendall's tau **0,42–0,64** entre juízes; 1/5 a 3/4 de posições adjacentes do leaderboard estatisticamente indistinguíveis.
- **Principle-Bench** (2608.14329): juiz de 120B cai **47 pontos** (0,74→0,27) com keyword-stuffing; juiz de outra família concorda só a **kappa=0,16**.
- **YouZhi** (2606.05868): transição **GQA→MLA por camada** (FreqFold adaptativo) reduz degradação de PPL em **até 35%** vs. baseline uniforme; 7B: **+12,3%** de score e **2,69×** concorrência; 14B: +7,0% e 2,43×.
- **QA + text-to-SQL em português** (2202.04048): classificador que roteia a pergunta para um de dois módulos escolhe o método certo com **>99%** — "valida a estratégia modular".
- **Complexidade de textos** (1704.03013): **52%** de acerto com 5 níveis, **74%** com 3 níveis (SOTA em inglês, Feng: 74% com 4 níveis).- **NorBERTo** (2605.00086): encoder ModernBERT, **0,9191 F1** (MRPC) e **0,7689** (RTE); ASSIN-2 entailment ~0,904, ainda abaixo de Albertina-900M/BERTimbau-large.
## 2) O que "funciona de verdade"
Só há evidência de abstracts. Funciona: roteamento modular explícito (>99%, 2202.04048) e **abstenção por incerteza** (>80%, 2406.11657). Falha: usar juiz/roteador puro sem calibração — flutuação de ~5% (2609.33044) e queda de 47 pontos sob entrada adversarial (2608.14329). **Não existe** relato de usuário neste material sobre quantização, offload ou speculation; não dá para afirmar nada daí.

## 3) O que o zylos deve copiar/combinar
- **Roteador = gating barato sobre representações existentes**, no padrão ArmoRM (MLP raso por cima do backbone) e com o precedente de acurácia >99% de 2202.04048. Saída em **poucas classes**: 1704.03013 mostra que 3 níveis rendem 74% vs 52% em 5 — rotear "chat / código / decompilar" é mais acerto do que 8 categorias.
- **Compressão não uniforme por camada**: a lição do YouZhi (35% menos degradação de PPL com alocação adaptativa) é o argumento mais forte do material para dar mais bits às camadas que sustentam os ~3B ativos do MoE e menos às expert-only.
- **Confiança + fallback**: se o roteador declara baixa confiança (2406.11657), caia no caminho denso/lento em vez de errar.
- **Probe linear no hidden state** como portão de qualidade do rascunho/decompilador: 2607.11871 mostra projeção linear simples prevendo falhas — barato de rodar em tempo real, sem segundo modelo.
- **Metria própria com flip rate**: dado de 2609.33044, medir estabilidade por item, não só média.

## 4) Hype / não serve ao PC
- Juiz de **120B** (2608.14329), ArmoRM-8B, Albertina-900M, YouZhi-14B em NPUs Ascend: fora de 6 GB VRAM / 23,7 GB RAM.
- **SpectreGAN/FastSpec** (primeiro item): é detecção de gadgets Spectre com BERT, sem relação com MoE, quantização ou decompilação de binários.
- **Steering causal de activations** exige escrita em hidden states por camada — pesquisa cara, não otimização de inferência.
- **RRM-Bench-1K / robótica** (2611.20741) e os benchmarks pt-PT (ALBA, AMALIA, NorBERTo) são irrelevantes para o objetivo, exceto NorBERto como encoder pequeno de roteamento em português.
- Correr leaderboard: com 1/5 a 3/4 das posições adjacentes indistinguíveis (2609.33044), ganho micro é ruído.

— claude-opus-5-5 via GhostCLI · entrada 5490 / saída 3779 tokens
