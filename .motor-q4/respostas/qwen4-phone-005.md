<!-- modelo: claude-fable-5.2 -->
## 1. O que isto é, de verdade
**Não é código** — é um relatório de avaliação em markdown. Não há funções nem classes; só caminhos citados: `bench/run.py` (harness próprio, escreve `llama-server` b12973 via endpoint OpenAI chat), `bench/prep.py` (recorta datasets HF em JSONL), `quant/s3/ho60_clean.py` (auditoria de contaminação do held-out), `quant/logs/*.log`, `engine.args` com `NORD_TOPK` e `--nvq-hot`. **O algoritmo de quantização não aparece aqui.**

## 2. Quantização, calibração, formato, métricas
- **Formato:** pesos custom "v3hi NVQ2" (~2 bpw nos experts), router de 256 experts, densas `hc` e `qkv_gate` em IQ4_NL; ids `router-e256`, `d4-hc`, `d-qkv-iq4`.
- **Alocação por peça:** só por *classe de camada* (expert / router / densa). Não há fórmula bits-por-tensor nem sensibilidade por tensor.
- **Calibração:** `calib/mix/codechat.txt`, ~65k tokens, com destilação.
- **Qualidade:** acordância de top-1 vs logits Q8_0 (%), KLD médio, perplexidade, e downstream (GSM8K exact-match, MMLU 0-shot CoT, HumanEval/MBPP pass@1, IFEval strict prompt-level), mais contagem de *repetition loops* e de respostas que batem no length cap.
- **Held-out:** `ho60.txt`, 76 chunks × 512 tokens; 17 chunks dividiam ≥48 tokens com o texto de calibração → split "clean 59".
- **Velocidade:** tok/s em duas condições.

## 3. CPU vs GPU
Avaliação: **100% GPU** (RTX PRO 6000 Blackwell, CUDA, todas as camadas, 8 slots, greedy, seed 1234, `--jinja`, thinking off). O build em si roda em CPU ARM (Snapdragon 765G). Nenhum número de GPU de laptop.

## 4. Números concretos
- Phone 2-bit a 8 experts: MMLU 85,7 (vs 86,1); GSM8K 93,0 (vs 97,2); HumanEval 88,4 (vs 92,7); MBPP 79,8 (vs 86,0); IFEval 76,7 (vs 80,0). PPL 2,177 vs 2,165; KLD 0,196/0,208.
- **top-k=4 custa 8–29 pontos — e o Q8_0 cheio cai igual** (−3,6/−14/−11/−11/−24). Parcela atribuível aos 2 bits: 2–5 pontos.
- Quants desktop IQ2_S-Q8/IQ3_XXS-Q8 (25–27 GB) ficam 1–5 pontos do cheio.
- Loops: 0 → 7 → 87 (1.462 respostas).
- Cache: 192→16 experts quentes: 9,2→3,2 GB (8,2→2,3 GB pós-PR#18), 7,0→2,6 tok/s, **respostas idênticas 5/5**.
- Backend move resultados: 85,7% (CPU) vs 87,4% (GPU) same-top.

## 5. Para o zylos
**Copiar:**
1. **Cache de experts quentes em RAM, resto no NVMe**, ordenado por perfil offline (`nvq-rank-chat.bin`): economiza RAM sem alterar a saída. É literalmente o seu SSD+RAM+GPU.
2. **O truque do stand-in GGUF**: gravar valores custom em slots Q8_0/F32 para medir o seu quant em llama.cpp/CUDA **sem escrever kernel**. Com 6 GB de VRAM isso te dá avaliação rápida enquanto a inferência real faz offload.
3. **Separar top-k de bpw** com coluna de controle; protocolo pareado, seed fixo, IC 95%, auditoria de contaminação do held-out.
4. Suíte mínima: same-top + KLD + GSM8K + IFEval.

**Não serve:** números de Snapdragon/UFS/huge pages de 1 GB (seu regime é outro); MTP; e nada de quantizar/melhorar — este repo **só mede**. Para a sua fase de quantização+destilación você precisa do `quant/` e do engine, não daqui.

— claude-fable-5.2 via GhostCLI · entrada 4681 / saída 3050 tokens
