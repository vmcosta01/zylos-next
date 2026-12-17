<!-- modelo: claude-fable-5.2 -->
**Aviso:** o material recebido contém **só resumos do arXiv** (1 arquivo). Não há GitHub, r/LocalLLaMA nem Hacker News; na seção 2 uso os resultados negativos que os próprios autores reportam.

## 1) Técnicas com número medido
- **arXiv 2612.17856 ("Qwen4‑35B‑A3B on One H100")** — a arquitetura é Gated DeltaNet + sparse attention + MoE de 256 especialistas + tabela n‑gram de **20,5 GB** + cabeça MTP. Com a tabela em host, a GPU segura **39,7 GB** de pesos. vLLM+MTP: **355 tok/s** single‑user conversacional, **4.050 tok/s** @64. MTP dá **+15–88%** em vLLM/SGLang/TokenSpeed e **nada** em llama.cpp. **3 draft tokens nunca foi mais rápido que 2**. KV em NVFP4: decode muda poucos %, **prefill 5–9% mais lento** que FP8, pool **2,1×** os tokens de BF16. Prefix caching: **2,5×**.
- **RIVET (2612.01990)** — self‑speculative sem treino e *lossless* para MoE: feedback do verificador → pular FFN; estatísticas do roteador → orçamento de especialistas por camada; scores do roteador → especialistas ativos. **Até 1,55×**.
- **LuckySpec (2612.19204)** — CoPrune+DriftGuard: no **L4 de 24 GiB com Qwen4‑35B‑A3B (Strata)**, **+5,9–12,3%** de decode sobre um drafter MTP destilado (vocab 32K), acurácia quase baseline; no RTX PRO 6000 Blackwell (Qwen3.8‑125B): +18,7–20,1% (488,9→583,4 / 549,4→659,6 / 493,4→585,7 tok/s).
- **FlexMoE (2606.27866)** — espaço de pesos *fatiável* compartilhado entre orçamentos; um único fine‑tune de budget médio transpara para budgets não vistos; troca de budget em runtime via co‑design de kernel. Em Qwen2‑57B‑A14B mantém **~99,8%** cortando **50%** dos parâmetros roteados.
- **DALI (2602.03495)** — offload MoE para PCs locais: atribuição CPU/GPU como otimização 0‑1 resolvida por *Greedy Assignment*, *Residual‑Based Prefetching* e cache workload‑aware. **O resumo enviado não traz números.**- **HabitController (2612.20085)** — gate em CPU, passo mediano **0,03–0,05 ms**; em qwen4‑35b‑a3b corta **70,3%** das chamadas trocando por 9,7 pp de sucesso.
- **TAP (2612.19882)** — guarda formal fora do modelo: em Qwen4‑35B‑A3B, tarefas conformes **56,5%→80,4%**.- **Transparent‑compact (2610.20116)** — erros confiantes **7–16 pp** menores; recall **94–100%** após 3 rodadas de compactação.
- **Clover (2611.24636)** — 35B/3B difusivo; 73,6 SWE‑bench Verified; variante de decisão: 90,37%→93,88%.
## 2) O que funciona / o que falhou

**Funciona (medido, inclusive em GPU apertada):** MTP fora de llama.cpp (+15–88%), prefix caching (2,5×), pruning de verificação em 24 GiB (+5,9–12,3%), gating de CPU sub‑millissegundo.
**Falhou:** MTP em llama.cpp (ganho zero); 3>2 draft tokens; NVFP4 em prefill; MTP sob carga em workload fixo (queda de throughput).**Negativos honestos:** BCOS (2612.14209) — 3‑step vs one‑step em Qwen4‑35B‑A3B: **−3,3 pp, IC [−9,9, +3,3]**; os autores dizem que não estabelece ganho confiável. FORGE (2610.16890) troca 1,3–2,8× de throughput por perda de acurácia.
**Lacuna:** nada no material mede ~4 bits em Qwen4‑35B‑A3B, nem decompilação de binários — não há base para "melhor que todas as existentes".
## 3) O que o zylos deve copiar/combinar
1. **Base multi‑budget (FlexMoE)** em vez de um ponto fixo: um só arquivo fatiável com orçamentos ~2/3/4 bits troca em runtime — isso é o que dá "melhor que as existentes" por flexibilidade, e casa com "reescrever o arquivo do modelo".
2. **Engine própria em Rust**, não llama.cpp: MTP não rende lá (2612.17856). Use **2 draft tokens** e cabeça MTP embutida.
3. **Rascunho especulativo = RIVET + LuckySpec**: RIVET é lossless e reaproveita o próprio roteador; LuckySpec foi medido num GPU de 24 GiB, o cenário mais próximo dos seus 6 GB.
4. **RAM+SSD+GPU sem travar = DALI** (atribuição dinâmica + prefetch por resíduo + cache workload‑aware) com a **tabela n‑gram de 20,5 GB em host**, como em 2612.17856.
5. **Roteador de decisão = HabitController + TAP**: decide barato na CPU (corta 70,3% das chamadas) e escala ao MoE só quando precisa; regra crítica verificada fora do modelo (+24 pp).
6. **Contexto**: transparent‑compact, não sumário do modelo — protege a RAM.

## 4) Hype / não serve ao seu PC

- **FORGE**: exige datapath RGU em SystemVerilog — inexistente numa RTX 3050.
- **TAOT‑MoE (2608.03676, 1,43×, −74% comunicação), Pipeline MoE (2304.11414, 1,75×), CompassMax‑V3 (2512.07710)**: treino multi‑node/cluster.
- **SMoES (2604.23996)**: MoE‑VLM (visão), fora do alvo. **DVD‑Quant (2505.18663)**: 4 bits/W4A4, mas para *Video* DiTs — não valida LLM.
- **BCOS**: planner multi‑passo sem ganho confiável.- **Clover 680 tok/s**: medido em GB300, só headline.
- **NVFP4**: vale pelos 2,1× de KV, não por decode.

— claude-fable-5.2 via GhostCLI · entrada 8282 / saída 6473 tokens
