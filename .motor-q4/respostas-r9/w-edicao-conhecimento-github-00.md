<!-- modelo: claude-opus-5-5 -->
## 1) Técnicas com números medidos

- **ROME / MEMIT em escala real** — `kishorhange111/model-editing-from-scratch` (GPT-2 XL 1,5 B, 48 camadas, covariância de 204 k tokens WikiText‑103, 1 L4): ROME = **6,5 s/fato**, score CounterFact **0,822** (eficácia 94 %, paráfrase 77,3 %, vizinhança 77,4 %); **MEMIT 100 fatos em 59 s (~0,6 s/fato), score 0,869**; fine‑tuning de camada só 0,567. Causal tracing: pico do MLP na **camada 17 (AIE 0,065)**, residual stream carrega o fato até ~camada 13, atenção só atua tarde (pico 32, AIE 0,113).
- **ROME sequencial degrada**: 100 edições = 1117 s, especificidade 77 %→75 %, entropia 6,05→5,89 (mesmo repo).
- **Batch massivo**: `scalable-model-editing/unified-model-editing` (EMMET) — batches de **10 k edits igualando MEMIT**; o paper anexo (arXiv 2401.07453) chama isso de esquecimento gradual/catastrófico.- **Edição por espaço nulo**: `jianghoucheng/AlphaEdit` (475★, ICLR 2025 *Outstanding Paper*) — projeta a perturbação no espaço nulo das matrizes de chave preservadas.
- **Aritmética**: `Impius-Lab/weight-space-engineering` — edição em forma fechada sem `backward()`; em `bfloat16` a gramiana trunca modos ~3e‑3 e vaza **>5e‑2 de interferência Frobenius**; SVD em **float64** segura drift **<1e‑12**. Também avisa que inverter `[d_out,d_in]` vs `[d_in,d_out]` corrompe **sem lançar erro**.- **Editar camada arbitrária**: `SDUM-Liu/Free-IPR-Backdoor` aplica ROME/MEMIT num `img_linear`: cosseno 0,0496→**0,5894**, L2 26,40→**17,04**; perturbação relativa de pesos ~1e‑3.
- **Covariância melhorada**: `andreyivan4enkov/resonance_rome` (GPT‑2 small, ppl base 36,33, 14/14 fatos) — menos dano colateral em **10 de 12 camadas** que o ROME padrão.
## 2) O que funciona e o que falha na prática

- **Funciona**: edição quirúrgica em segundos, sem retraining, com corpo longo em retrieval e só fatos curtos nos pesos (`AdityaAA2004/llm-knowledge-editor`). Métricas: GPT‑2 XL ROME 96,5/75,41/100 vs MEND 58,3/44,88/94,2; Llama‑2 7B ROME 92,45/87,04/99,63 (`pritamgouda11`, 1★). Multi‑hop continua ruim.
- **Falha crítica no Windows** — `FauReam/NeuralEditor` (Qwen2.5‑7B, 4‑bit, VRAM <8 GB, **~5,2 GB medidos**): travava em **4–7 min**, melhorou para ~10 min, **travamento em idle nunca resolvido**; carregar o LLM em thread daemon mata o processo; `python -m` causa conflito de contexto CUDA; precisou de `_inference_lock` + `CUDA_LAUNCH_BLOCKING=1`.
- **Trade‑off honesto**: no CounterFact (n=100), `resonance_rome` dá **melhor especificidade e pior generalização de paráfrase** — o próprio autor marca como rascunho, não revisado.
- **Apagamento é aproximado**: `llm-knowledge-editor` usa LEACE com forward‑hooks; covariância rank‑deficiente ⇒ suprimir, não remover.
## 3) O que o zylos deve copiar/combinar

1. **Arquivo canônico externo** (`llm-knowledge-editor`): Postgres como verdade, pesos como artefato derivável, checkpoint a cada edição (~3–4 GB). Isso *é* o "decompilador" do zylos: reescrever o arquivo de fatos e regenerar só os deltas, com rollback.2. **MEMIT em batch** (0,6 s/fato) + **ROME** para 1–2 fatos, e **nunca** ROME sequencial (1117 s/100 edições e perda de especificidade).
3. **AlphaEdit (espaço nulo) + regra float64** do `weight-space-engineering`: computar `C`/SVD em float64 e gravar o delta só depois — num modelo 4‑bit, gravar direto corromperia silenciosamente.
4. **Rollback por hash** (`marcobarreto007/F51-Darwin-SSD`: 196.608 carimbos SHA‑256, 136 testes) — barato de imitar por camada.
5. **Alvo de edição**: down‑proj do MLP em ~35 % da profundidade (17/48 no GPT‑2 XL), preservando atenção.
6. **Disciplina FauReam**: um único dono do modelo por vez (`CELERYD_CONCURRENCY=1` no `llm-knowledge-editor`) — evita exatamente os travamentos dele.

## 4) Hype / não serve- `Impius-Lab` vende o livro (USD 49/ISBN) junto com o lab; o lab gratuito vale, o marketing não.
- `F51-Darwin-SSD`: carimbar *todo* neurônio de um MoE 56,8 B não cabe nos 23,7 GB de RAM — copiar a ideia, não a escala.
- MEND: pior resultado em GPT‑2 XL e exige treino.
- `pritamgouda11` e `PreethiGuru` são projetos de curso; números ok como ordem de grandeza.
- Servidor web/Cloudflare/túnel (NeuralEditor) e Slurm/Matterport3D (Free‑IPR) não servem.
- **Lacuna real**: nada no material mede MoE (56,8 B/3 B ativo), nem roteador ou rascunho especulativo, e MEMIT a 1.000 fatos *não foi rodado* (`model-editing-from-scratch`).

— claude-opus-5-5 via GhostCLI · entrada 15202 / saída 5213 tokens
