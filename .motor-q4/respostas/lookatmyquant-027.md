<!-- modelo: claude-fable-5.2 -->
## 1. O que o código faz de verdade

É uma camada de "palavras de operador" sobre um grafo tensorial (`frame.py`): cada método é uma sequência de operadores (`split_index`, `split_scale`, `restrict`, `gauge`, `truncate`, `mask`, `contract`). `quantize_core()` materializa RTN grupo a grupo; `gptq_sweep`/`gptq_lazy` implementam GPTQ; `lowrank_plus_quant` é CALDERA; `awq_layer`/`awq_final` buscam escala+clip contra ativações reais; `magnitude`/`wanda`/`sparsegpt_sweep`/`slicegpt` são poda e truncamento.## 2. Algoritmos

- **Grelha:** `gptq_grid` (min/max por linha forçando o zero para dentro do intervalo) e `awq_grid`. `S=(hi−lo)/maxq`, `Z=round(−lo/S)`, assimétrica, por grupo `gs`.
- **GPTQ:** refit via `Environment(H)` (Cholesky/autovetores), coluna a coluna; `gptq_lazy` aplica o refit de forma preguiçosa por bloco.
- **AWQ:** busca de escala por camada usando features reais (`attn_in`, `mlp_in`, `down_in`) + busca de clip.
- **CALDERA:** alterna `GPTQ(W−B)` e SVD whitened de posto k, fatores em 16 bits, `iters=2`.
- **SliceGPT:** gauge canônico pela covariância do sinal + truncamento por segmento.
**Não existe aqui:** KL, perplexidade, holdout, **alocação de bits por tensor**, formato de arquivo ou benchmark de velocidade. A única métrica é `energy_kept` (energia espectral retida) em `slicegpt`.
## 3. CPU vs GPU

Quase tudo numérico roda **em CPU e em float64** (`W.cpu().double()`): `rtn`, `gptq`, `svd`, `wanda`, `sparsegpt`, CALDERA. A GPU só é pedida em `awq_layer` e `slicegpt`, que precisam de forward real (`batched`, `attention`, `rope`) sobre o modelo em `dev`.

## 4. Números concretos

`maxq = 2**bits − 1`; domínio `INT(bits)`; grupo `gs` (parametrizado, sem default); `block=128` no SparseGPT; `iters=2` no CALDERA; clamps `1e-5` (`awq_grid`) e `1e-6` no Cholesky de contingência; `k` e `keep` como fração. "Several times faster" para `gptq_lazy` **sem medição**. Zero GB/s, tok/s ou ppl.

## 5. Para o zylos

**Copiar (fórmulas/protocolos):**
- `gptq_grid` literalmente: o zero-in-range é o que mais protege em 4 bits.
- Wanda `|W|·√diag(H)`: custo ~nulo e, num MoE com ~3B ativos, é o melhor proxy de "este expert/slice importa".
- `sparsegpt_sweep` (bloco 128, score `W²/diag(H)`) para colunas outliers — vetorizável e barata.
- CALDERA **só nas matrizes densas compartilhadas** (atenção, router), nunca nos experts.
- O protocolo AWQ camada-a-camada com ativações reais: roda em streaming e cabe nos 6 GB.
- A estrutura lazy/blocked no lugar do loop coluna a coluna.
**Não servir:**- float64 em toda parte — no i5-13420H custa o dobro de RAM e ~metade do throughput; use fp32 com acumulação em fp32.
- `for j in range(n)` em Python: inaceitável; GPTQ bloqueado por grupo, em chunks.
- A abstração tensor-network (`Core`/`Net`/`gauge`): em Rust vira overhead sem ganho. O alvo é array plano + arrays de scale/min à la GGUF q4_K, com mmap do NVMe.
- E falta exatamente o que o zylos precisa: formato de arquivo, KL/perplexidade em holdout, **orçamento de bits por tipo de tensor** (experts a ~3 bits, atenção/router a 6–8) e planejamento SSD/RAM/VRAM.

— claude-fable-5.2 via GhostCLI · entrada 4907 / saída 3819 tokens
