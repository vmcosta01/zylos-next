<!-- modelo: claude-opus-5-5 -->
## 1. O que este arquivo faz de verdade
Não é código, é um **log de experimentos** que referencia CLIs (nenhuma classe). Ferramentas citadas: `bench/loops.py` (conta loops de repetição), `quant/s3/hstudy.py` (erro de saída do bloco MoE por camada + estudo de Hadamard), `train_k4.py --exclude` (destilação contra logits Q8), `mix_build.py` (orçamento do *hot set*), `run_mix.sh`, `mixc_sens/probe/plan.py`, `nvq3_fmt/merge/apply.py` + `quant/nvq3_pack.py` e `engine/nord/model.c` (formato NVQ3), `ho60_clean.py`. Tudo é julgado contra Q8_0 a 8 especialistas em texto held-out (`ho60.txt`).
## 2. Quantização, calibração, alocação, formato, métricas
- **NVQ2**: codebooks 2‑D aprendidos, escalas de grupo G64 de 4 bits, ajuste ponderado por ativação (imatrix). Tiers: d2k4 = 2,125; d2k5 = 2,625; d2k6 = 3,125; d4k7 = 1,875; d4k6 = 1,625 bits/peso (escalas+ids inclusos).
- **Alocação**: experts ranqueados por peso roteado; mixC = tabela de sensibilidade (5 baldes 32/32/64/64/64 × papéis gate+up / down) + peso por camada vindo de um *KL probe* (uma camada a d4k6) + **knapsack múltiplo-exato** sobre 160 células + GPTQ com Hessianas.
- **Calibração**: 790 gerações greedy do próprio modelo (traces de raciocínio, itens GSM8K removidos), com logits Q8 e entradas MoE capturadas.
- **Métricas**: same‑top‑token, KLD vs Q8, PPL, erro do bloco MoE em 16k tokens, GSM8K/HumanEval/MBPP/IFEval, e contador de loops. **Velocidade: não existe nenhum número de tokens/s.**

## 3. CPU vs GPU
O doc nunca especifica. Por inferência: VQ, GPTQ, Hessianas e destilação pedem GPU; o runtime (`engine/nord/model.c`) é o que roda em CPU no phone (hot set em RAM, resto em flash).

## 4. Números concretos
- Vazamento de calibração: 17/76 chunks com 48–511 tokens em comum; 90,46%/0,196 → 90,97%/0,208 no split limpo.
- Hadamard: +3–5% de erro. k por token: sem ganho (k4 KL 0,266/85,9%; k8 0,156/89,3%).- Bits mistos iguais em média: **−40% de erro** por camada, mas o modelo todo piorou (0,248 vs 0,196; +27% KLD).- Poda 256→192: ho60 87,42%→87,95%, mas loops 87→142 de 1.462 e GSM8K 80,6→79,4.
- mixC: planejado 0,67× erro, real 1,18× pior. Destilação: calib KL 0,262→0,186 (−29%), ho60 só −8%, same‑top caiu 88,28→88,08, drift de router 0,048.


⚠️ resposta CORTADA no teto de max_tokens; aumente max_tokens se precisar do resto.

— claude-opus-5-5 via GhostCLI · entrada 3722 / saída 3000 tokens
