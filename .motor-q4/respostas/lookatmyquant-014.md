<!-- modelo: claude-opus-5-5 -->
## 1. O que o código faz de verdade
Só um **harness de avaliação**, não quantiza nada. `main()` carrega um modelo de referência em fp32 (`base()`), aplica em cada spec de `--models` a função `apply_spec` (de `math_eval`) que monta/dequantiza o modelo, e para cada janela de texto calcula **KL(original ‖ modelo) no vocabulário inteiro**. Núcleo:
`float((r.exp() * (r - o)).sum(-1).mean())` — com `r`/`o` já em `log_softmax`, isto é KL direto por posição, média sobre as 511 posições. Não há Kalpan, GPTQ, AWQ, erro de reconstrução nem Hessiana aqui.

## 2. Calibração, holdout, formato, velocidade
- "Calibração" é apenas fixação de dados: WikiText-2 test, janelas embaralhadas com `randperm` seed 0; e holdout de `--sources mix` (`compiler_arch.TextMix`, seed 3) ou arquivo `.pt` com chaves `"windows"`/`"records"`.
- Agregação em dois níveis: média por fonte, depois média das fontes — macro-média, e `"wikitext KL"` reportada **separada** da média das 13 fontes.
- Formato de saída: JSON `indent=1`, reescrito após cada modelo; `res["seconds"]` é tempo de parede do script (não tokens/s).
## 3. CPU vs GPU
Tudo em `DEV` importado de `quantize`; `dtype=torch.float32` + `.to(DEV)`. `torch.cuda.empty_cache() if DEV == "cuda"`. Sem GPU é possível, mas lento.

## 4. Números concretos64 janelas × 512 tokens = ~32k tokens; 4 janelas/fonte × 13 fontes; logits em fp32; `logits[:, :-1]` → 511 posições; KL impresso com 4 casas; vocab default `Qwen3.5-4B`; sementes 0 e 3.

## 5. Para o zylos
**Copiar:** (a) a *métrica* — KL distribucional vs. o modelo original é o critério certo, melhor que perplexidade, e a fórmula de uma linha vale a pena; (b) macro-média por fonte + holdout separado do conjunto de calibração; (c) spec-driven loading (`apply_spec`) para o avaliador não saber como a quantização é feita; (d) sementes fixas e janelas como tensor de token-ids + `records` nomeando a fonte.

**Não serve:** (a) referência em fp32 residente — 56,8B em fp32 ≈ 228 GB; com 23,7 GB de RAM é impossível. Pré-compute os logprobs do original uma vez e guarde em SSD; (b) 32k tokens é sinal fraco para decidir alocação de bits em ~57B de parâmetros — bom para *ranquear*, insuficiente para *certificar*; (c) só next-token, sem KV cache (`use_cache=False`) e batch 1: não captura erro composto em geração longa, que é justamente o modo de falha de quantização agressiva — falta um teste de geração e de latência/tokens/s, crucial no seu objetivo SSD+RAM+GPU; (d) recomputa o forward da referência a cada modelo (desperdício); (e) `torch.load(..., weights_only=False)` executa código arbitrário de `.pt` baixado — risco real.

— claude-opus-5-5 via GhostCLI · entrada 1368 / saída 2382 tokens
