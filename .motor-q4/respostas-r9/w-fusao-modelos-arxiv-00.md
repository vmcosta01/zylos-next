<!-- modelo: claude-opus-5-5 -->
**Aviso de escopo (leia primeiro).** Nesta leva não há post do r/LocalLLaMA, nem relato de usuário, nem **um único número** de tokens/s, KLD, PPL, GB de RAM ou VRAM — é só resumo de arXiv. Logo, nada aqui fala de Qwen4‑35B‑A3B, 4 bits, offload NVMe+RAM ou especulação. Sem número no material = digo "sem número".

## 1) Técnicas e números do material
- **TIES‑Merging** (2306.01708v2): TRIM (zerar deltas pequenos) + ELECT SIGN (resolver conflito de sinal) + fundir só os alinhados. Resumo sem número.
- **DELLA‑Merging/MAGPRUNE** (2406.11617v1, `declare-lab/della`): dropout por magnitude com rescale 1/(1−p); **+2,4 pts** em média vs baselines de delta‑pruning, **+3,6 vs TIES**, +1,2 vs DARE, **+11,1 vs TA** sem pruning (AlpacaEval, GSM8K, MBPP; experts LM/Math/Code).
- **Altair‑Nidhogg** (2611.27550v1) — dados mais duros, 156 modelos: média de 4 especialistas mantém **52%** [38,64] com +1,7 geral; **TIES 64%** [50,76] com +1,5; soma completa 42% [3,63] com **−9,0**; DARE não repara a soma (**−0,4**); ensembles de predições **26–54%**; **fine‑tune conjunto 120%** [104,162] e 116%; trocar a seed de um expert move a média até **8 pts (23 na soma)**; de 10 previsões fixadas, 1 valeu, 1 em parte, **7 falharam**; fora‑da‑família ficam a ≤2,6 pts do fine‑tune simples.
- **DAM** (2410.08371v1, `arcee-ai/DAM`): só coeficientes escalares aprendíveis; soups simples rendem quando a similaridade é alta.- **Escala** (2410.03617v1, 1B–64B, até 8 experts): fusão funciona melhor com base forte, modelos maiores fundem mais fácil, e melhora generalização consistentemente.
- **Gradiente por incerteza** (2310.12808v2): melhora desempenho e robustez a hiperparâmetros em LLM e ViT.- **TaLoS** (2504.02620v1): vetores esparsos, sem linearização, só parâmetros de baixa sensibilidade a gradiente → eficiência de treino/inferência (sem número).
- **RADIN** (2401.17790v1): aproximar soup por logits médios; **até 4%** (ImageNet) com orçamento menor que o greedy.
- **Soups reproduzido** (2301.10092v1): Pruned Soup > uniform/greedy; soups venceram o melhor individual na ViT, mas foram **piores** em ResNet/EfficientNet.

## 2) O que funciona / o que falha
Funciona: **TIES > média > soma** (2611.27550v1) e fusão com base forte melhora generalização (2410.03617v1).
Falha: soma crua (−9,0), DARE sobre soma (−0,4), ensemble de predições (26–54%), instabilidade de seed (8/23 pts), soups em ResNet/EfficientNet. E o limite: **nenhuma fusão igualou o fine‑tune conjunto (120%)**; 7 de 10 previsões teóricas falharam (2611.27550v1).

## 3) O que o zylos deveria copiar/combinar
- **Merge podado**: MAGPRUNE/TIES para aparar o delta (menos bytes = menos RAM e menos paging de NVMe) + só escalares via DAM, escolhidos por logits médios (RADIN) — busca barata para CPU.
- **Delta esparsa estilo TaLoS**: manter só o delta no SSD e trocar por demanda, casando com o roteador.
- **Até ~8 experts derivados da base forte** (2410.03617v1), validando em *held‑out*, não só held‑in.
- **Roteador**: usar RSF/RPF do **RouteMark** (2508.01784v1) como telemetria de qual expert ativou — leve e é exatamente a inspeção que o "decompilador" precisa; somar **MetaCheckGPT** (2404.06948v2, meta‑regressor com incerteza) e o padrão do **KInIT** (2402.13671v2, PEFT + calibração de limiar por classe) para fundir modelo pequeno com estatística; gate por complexidade intrínseca/extrínseca (2303.04141v1).
- **Se houver treino**: joint fine‑tune é o que ganha (120%) — fusão é plano B.
- **Decompilação em cadeia**: **PPTC** (2311.01767v2) mostra 75,1% em turno único vs **6% de sessão** por acúmulo de erro → validar cada passo com checkpoint. **MergeGuard** (2404.05188v2): marca d'água não sobrevive a merge, fingerprint sobrevive.

## 4) Hype / não serve no i5‑13420H + 6 GB
- Toda a metade evolutiva (2208.02809v2, 2209.13233v1, 2209.06399v1, 2504.07152v1, 0910.3068v1, 2312.03243v4, 2402.18749v1): fora do tema, zero número aproveitável.
- **YouZhi** (2606.05868v1): 2,69×/2,43× de concorrência e −35% de PPL são ganho de KV cache em Ascend/vLLM; nosso gargalo é banda de RAM/NVMe e 3 B ativos, não concorrência.
- **Self‑Soupervision** (2602.02890v2) e **LT‑Soups** (2511.10683v2): visão/CLIP, não LLM de texto.
- **ReX‑GG** (2610.41901v1): 0,778 é "precisão percebida" em estudo com usuários; multiplicar inferência é inviável em 6 GB.
- **AutoDroid** (2308.15272v4): 90,9% com GPT‑4/Vicuna on‑device, não reproduzível aqui. **RETA‑LLM**, **ADAPT** (2009.01712v1) e **hosting** (2611.34383v1): fora do objetivo.

**Conclusão honesta:** "melhor que todas as existentes" não é sustentável por este material. Traga a parte 2 (GitHub/LocalLLaMA) com tokens/s e PPL antes de prometer.

— claude-opus-5-5 via GhostCLI · entrada 10267 / saída 7987 tokens
