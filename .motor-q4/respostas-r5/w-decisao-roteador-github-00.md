<!-- modelo: claude-fable-5.2 -->
## 1. Técnicas com número medido

**Cascade vs. preço relativo (yuchengwang-stat/cascade-router, 1,5B→7B locais, 1.250 itens out-of-fold):** identidade `saving(r) = 1 − 1/rho − r`. Com rho = 2,52x e r* = 70,3% para paridade, a cascata custa **+14,1%** vs. sempre-grande; só paga se rho > 3,37x (Groq 70B rho 5,41x → +11,2%; Gemini rho 7,60x → +16,5%).**Qual sinal decide:** cascade-router mede AUC **0,757** (roteador aprendido) vs **0,705** (só query) — mas pré-roteamento é **10–30% mais barato** em toda a curva, porque a chamada obrigatória ao small já é **39,7%** da conta. BadagiAnanya mede AUC para prever erro do 3B: **logprob 0,77**, regras 0,52, DistilRoBERTa 0,51, **RouteLLM BERT 0,49**.

**Latência real:** BadagiAnanya (1.050 itens, Llama 3.2 3B vs 3.1 8B em Ollama, teste de 542): sempre-grande 73,4% / 3,67 s / p95 16,5 s; regras+cascata 72,9% (CI 96,1–102,4% do sempre-grande) / **1,84 s / 7,9 s**, 29% de escalonamentos; random à mesma taxa 69,6%.
**4 bits medido (michalwolinski/nemotron-decision-model-dgx-spark, Nemotron 3.5 Decision 8B):** NVFP4 95,3% vs BF16 98,3% nos 3 campos → **4 bits custa 3,0 pontos** (38/1000 tickets mudam), mas latência mediana **39,8 ms vs 105,0 ms**. Cutoff de confiança **0,9** retém 840/824 tickets **sem nenhum erro** (os 17 e 47 errados vão todos para cima). Throughput: NVFP4 94,7% vs BF16 94,4%, mediana 57,4 ms.

**Garantia estatística (GuardedCascade):** CRC/LTT dão perda ≤ α com prob ≥ 1−δ (ex. 2%/95%) — mas o próprio README diz: **nenhum experimento em LLM real rodou**, só validação sintética; GPU está em `HARDWARE_TODO.md`.
## 2. O que funciona / o que falhou na prática

- **Funciona:** a confiança do próprio modelo (BadagiAnanya: cascata só de logprob = 72,7% a 28% de chamadas, 68,7% de "economia"); cutoff de confiança alto (Nemotron); thresholds simples — o ajustado 0,72 ficou próximo do 0,70 adivinhado na semana 1 (BadagiAnanya).
- **Funciona como infraestrutura:** N tiers escalando "um salto por vez" + fallback de tier + cache semântico (Varshini0511/InferenceRouting); cache FAQ com similaridade ≥ 0,75 a custo 0 (Zhussain13/SmartModelRouter); mocks determinísticos que rodam sem GPU (inferouter, 46 testes).
- **Falhou:** classificadores de prompt — DistilRoBERTa deu AUC 0,78 nos dados do RouteLLM e **0,51** no benchmark (BadagiAnanya); o próprio RouteLLM BERT cai para 0,49, ≈ random (70,4% na própria fração). E o achado mais duro: **ruído de formato de prompt = 7,5 pontos**, maior que todo efeito de roteamento medido (cascade-router).
## 3. O que o zylos deve copiar/combinar

1. **Gate por logprob/top-k entropy do próprio Qwen-4bit**, não por classificador. É o único sinal com AUC > 0,7 nos dois repositórios.
2. **Pré-roteamento query-only para não travar:** GuardedCascade avisa que streaming não baixa o time-to-first-token porque é preciso pontuar a resposta inteira antes de escolher estágio. Para o i5-13420H, rotear antes de gerar preserva TTFT — e cascade-router mostra pré-rotear é 10–30% mais barato.
3. **Cutoff tipo "0,9 → só escala o resto"** (Nemotron), com o rascunho especulativo funcionando como o "small" barato: a medição de latência é 1,84 s vs 3,67 s (BadagiAnanya).
4. **4 bits é troca mensurada, não aposta:** no modelo de decisão 8B, 4 bits custou 3,0 pontos e devolveu 2,6x de latência (Nemotron). Vale extrapolar com cuidado — o material **não mede** 4 bits num MoE de 56,8B.
5. **Metodologia honesta:** baseline de random-roteamento à taxa casada, comparação pareada (IC ~2x mais estreito), isotônica + ECE, out-of-fold (cascade-router).
6. **N tiers + fallback + cache** de inferouter/SmartModelRouter, com mocks para desenvolver sem GPU.

## 4. Hype / não serve

- **Spencerman1/FrugalGPT:** readme é aviso legal, zero dado técnico.
- **perceptron-papers:** só precificação de API — rho = 1 na sua máquina, irrelevante.
- **cobusgreyling/nemotron-think:**依赖 API NVIDIA; serve só a ideia de trace/replay.
- **BERT/router pesado:** AUC 0,49 (BadagiAnanya) e é peso morto no 13420H.
- **Docker + Prometheus + Grafana + NVML** (GuardedCascade, inferouter): overhead para um PC único.
- **vLLM/Container Toolkit** (inferouter): o repo só promete em GPU; o resultado headline (break-even em 10k req/dia, ~+47% em 1M) é **mock**, não LLM real.
- "18 ms engine local" na Awesome-Decision-Models: aparece só como menção, sem medição no material.

— claude-fable-5.2 via GhostCLI · entrada 13228 / saída 5202 tokens
