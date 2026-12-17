<!-- modelo: claude-fable-5.2 -->
## (1) O que este arquivo faz de verdade

Não é código: é um **relatório de verificação de paridade**. Não há nenhuma função, classe ou assinatura — o único "código" são *operator words* (um DSL informal de operadores: `Split`, `Restrict`, `Gauge`, `Mask`, `Truncate`, `Contract`, `Untie`, `Refit`, `sweep[...]`) que descrevem pipelines de compressão como composição de transformações. O artefato compara duas implementações de cada método: uma **referência** rodando layer-by-layer e uma versão "operator word" aplicada ao *mesmo estado de camada e mesmas entradas*, e depois end-to-end com calibração própria.

## (2) Algoritmos, calibração, formato, qualidade, velocidade

- **Métodos:** RTN, GPTQ (com `Refit(rest)` por coluna), AWQ (`Gauge(diag, folded)` + clip box), SVD/SVD-LLM (`Gauge(whitening)`), pruned: Magnitude, Wanda (`|W|·√diag H`), SparseGPT, SliceGPT.
- **Calibração:** 64 janelas aleatórias de 512 tokens de WikiText-2 *train*. **Holdout:** primeiras 64 janelas de WikiText-2 *test*, 32.768 tokens. Métricas: **PPL + KL vs original** + max logit gap.
- **Formato de arquivo:** nenhum. Não há serialização, layout, nem mmap/offload.
- **Velocidade:** **zero números.** Nenhum throughput, latência, pico de RAM ou tempo de quantização no documento.
- **Device:** nada declarado. Inferindo, é um harness determinístico de paridade; a exigência de códigos inteiros idênticos camada-a-camada torna a escolha de backend (ordem de FP/reduções) obrigatoriamente fixa.

## (3) CPU vs GPU

Indistinguível a partir do trecho. A única implicação prática: paridade 100% exige backend congelado, então GPU não é opcional para reproducibilidade, mas também não há nenhuma indicação de que algo aqui escalonaria para 35B.

## (4) Números concretos

PPL original **15.3147**. GPTQ w4 g64: **16.6588 / KL 0.0892**. AWQ w4: **16.7094 / KL 0.0963 / logit gap 1.2e-04**. RTN w4: 17.9178 / KL 0.1647. GPTQ w3: 21.1618 / KL 0.3180. Wanda 50%: 25.5225. SparseGPT 50%: 21.9255 (rel. diff 1.1e-10). Magnitude 50%: 2078.27. SliceGPT 25%: 78.8600. SVD keep 0.8: **890636.84** (explodiu) vs SVD-LLM keep 0.8: 40.2549. Bits/weight: **4.31** (w4 g64) e **3.30** (w3 g64). Caso de falha deliberada: GPTQ w3 com blocksize 128 vs 64 → agreement **77.265%**, rel. diff **3.1e-01**, logit gap **1.6e+01**.

## (5) Para o zylos

**Copiar:** o protocolo de duas fases (referência vs implementação, primeiro em estado de camada, depois end-to-end); *agreement* como **mínimo** sobre camadas/matrizes (métrica conservadora que pega bugs de plumbing); rel. Frobenius + max logit gap como guardrails; holdout separado de calibração e pequeno (64×512); a noção de overhead real de bits/weight (4.31, não 4.0) para orçar o modelo; a lição de que SVD bruta é pior que GPTQ e só volta a ser utilizável com whitening.

**Não serve:** nada de memória, mapeamento de pesos, streaming SSD→RAM→GPU, KV cache, MoE/routing (35B-A3B), nem qualquer caminho de "quantizar e melhorar" — aqui não há treinamento, fine-tune nem dados de domínio. SmLM2-360M denso não extrapola para 3B ativos. E o DSL de operators é overengineering se o alvo for só RTN/GPTQ/AWQ.

— claude-fable-5.2 via GhostCLI · entrada 2354 / saída 3165 tokens
