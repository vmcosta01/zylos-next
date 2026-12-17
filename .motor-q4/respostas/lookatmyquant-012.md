<!-- modelo: claude-opus-5-5 -->
## 1. O que o código faz de verdade
Não quantiza nada. É um **diagnóstico**: quão desigual é a importância dos canais de saída (linhas) de cada `nn.Linear`.

- `main()`: carrega um LM causal do transformers em **fp32** em `DEV`, congela pesos, enumera todos os `torch.nn.Linear` via `compiler_arch.decoder_layers`, e cria acumuladores `gg`/`yy` (float64, tamanho `out_features`) por camada.
- `keep(key)`: forward hook que soma `y²` e registra `register_hook` na saída para somar `g²`. Isso é uma **Fisher diagonal empírica** por canal.
- Loop: 24 janelas × 1024 tokens; com `--skip-calib` embaralha com seed 0 e descarta as primeiras (para não repetir as janelas de calibração do `quantize.py`). Amostra o próximo token do **próprio modelo** (`multinomial`) e faz backward só da log‑verossimilhança nas posições cujo próximo token é dígito (`kinds_of(x,tok) <= 1`).
- `imp = (gg*yy).clamp_min(1e-30)` → JSON + `torch.save`.

## 2. Quantização, calibração, bits, formato, medida, velocidade

Não há algoritmo de quantização, escala, KL nem holdout de qualidade. Só a álgebra da alocação: custo ≈ δ²·imp_i; larguras livres → custo governado pela **média geométrica**, larguras uniformes → **aritmética**; `bits/peso = 0,5·log2(AM/GM)`. Saída: `.pt` (dict de vetores float32 em CPU) + `.json`. Velocidade: cronometrada (`res["seconds"]`), log a cada 6 janelas — são 24 forward+backward, nada mais.

## 3. CPU vs GPU

Tudo roda em `DEV` (GPU se existir), forward+backward completo com `use_cache=False`. Não há caminho CPU. Para 56,8B/A3B o backward exigiria pesos fp32 (~227 GB) — inviável; os acumuladores são ínfimos, mas o grafo não cabe.

## 4. Números concretos

`Qwen3.5-4B`, `--n 24`, `--len 1024` (~24,5 mil posições), `1e-30`, top‑10% de linhas, `sorted(...)[len//2]` (mediana superior, não mediana real), `seed 0`. **Nenhum resultado numérico está embutido** no arquivo.
## 5. Zylos: copiar vs. não copiar
**Copiar:**
- O teste AM/GM como barômetro barato: se `0,5·log2(AM/GM)` der < ~0,2 bit, misturar bits por camada não paga — use 4 bits uniforme por grupo. Se der 0,5–1,0 bit, vale.
- O par de acumuladores `E[g²]·E[y²]` num único passe, em float64: custo de memória desprezível, é o jeito mais honesto de achar canais frágeis.
- A disciplina de holdout (`randperm` semeado) para nunca medir na mesma janela que calibrou.
- `share of importance in the top 10%`: serve para escolher as 2–3 camadas que merecem 6–8 bits.
**Não copiar:**
- A exigência de backward em fp32 (impossível no alvo; seria preciso dequant com autograd custom, e o código não faz).
- A máscara de dígito: viciaria o uso geral; pondere por tipo de token.
- Importância medida num proxy 4B transferida para um 56,8B MoE — a distribuição amostrada é outra.

**Orçamento:** 56,8B × ~4,2 bits ≈ 28–30 GB, empurrando VRAM+RAM (6 + 23,7). Rode este teste em poucas camadas, não no modelo todo.

— claude-opus-5-5 via GhostCLI · entrada 2406 / saída 4640 tokens
