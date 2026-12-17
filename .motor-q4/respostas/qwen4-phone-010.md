<!-- modelo: claude-opus-5-5 -->
## 1) O que o código faz de verdade- **Reescreve bytes de um arquivo `.nvq` v1 já pronto** (magic `NVQ2`), trocando só código/livro/escala por uma escolha melhor com GPTQ, mantendo o formato idêntico (`pack()` reproduz o layout; diretório de 120 entradas `struct '<IIQQ'` = M, K, offset, bpe).
- Núcleo: `gptq_encode()` (escolhe livro+escala por grupo de 64 e depois código de 4 bits por par, com feedback de erro coluna-a-coluna via U = Cholesky superior de H⁻¹), `hessians()`, `load_cap()`, `moe_out()`, `decode_v1()`; o `main` é um loop de 40 camadas.

## 2) Algoritmo, formato, métrica, velocidade
- **Não é 4 bits**: por grupo de 64 pesos são 16 B de códigos (nibbles lo/hi) + 1 B de meta (4b escala `k`, 4b livro) + 2 B de escala fp16 `D` por linha → **~2,13 bits/peso**.- Livro: 16 livros × 16 entradas, 2 iterações, erro ponderado pela diagonal amortecida de H (`Ig`); escala por quadrados mínimos: `k = round(Σ(Ig·W·Q)/Σ(Ig·Q²)/D − 1)`.
- Calibração: ativações do professor (x fp16 de 2048, 8 ids de expert, peso do router); H_e = Σ g²xxᵀ por expert; o `down` usa h = silu(gate_q·x)·(up_q·x) **já re-quantizado** (sequencial, estilo GPTQ).- Holdout: últimos 16384 tokens nunca entram em H; `--gen-cap` (24576 tokens de texto alheio) é **gate por camada**: se piorar no genérico, mantém os bytes v1.
- Métrica: `rel_err` ponderada pelo imatrix + erro relativo L2 da saída do MoE (val/gen). Sem perplexidade. Velocidade: só `sec`/`minutes` em JSON.

## 3) CPU × GPU

- **CPU**: memmap/`np.fromfile`, concatenação, `pack`→numpy, escrita, parser GGUF, `sys.path` hardcoded.- **GPU**: tudo que pesa — Cholesky, `cholesky_inverse`, `bmm`, gathers, matmul de `moe_out` (loop Python de 256 experts).
## 4) Números concretos
40 camadas, 256 experts, hidden 2048, 8 experts/token; NB=NE=16; grupo 64; `stride = 2+K/64+K/4`; `damp=0.01`; `eb=16`; `shrink=0`; 16384 holdout; 24576 gen; limiar `n < 4C → λ = 1−n/(4C)`; lotes de 32 experts; `1e-8·I`.

## 5) Zylos: copiar × descartar
**Copiar (ideias de alto valor):**
- Hessian **por expert**, ponderado por g² e por roteamento — é o coração e serve direto a MoE.
- Shrink para a diagonal do imatrix quando `n < 4C` (expert frio); sem isso, experts raros explodem.
- Amortecimento **relativo** (`damp·média(diag(H))·I`), livre de escala.
- Sequência gate/up → down, evitando compor erro.
- Protocolo holdout + gate por camada "não piorar" — barato e seguro para um sistema que quantiza em uso.
- Medir a saída do bloco, não só MSE de peso.

**Descartar:**
- O formato VQ em si: ~2,13 bpw, codebook duplicado por expert, escala fp16 por linha, *gather* para decodificar. O alvo é 4 bits e leitura sequencial SSD→RAM→GPU; indireção mata streaming e dequant fundido.
- Python/torch: `memmap(...).copy()` por expert, blob inteiro residente, loops de 256/16. H de 16×2048² em fp32 = 256 MB por lote + inversa — estoura 6 GB de VRAM e congela a máquina.- Constantes fixas (40/256/2048) e caminhos hardcoded.

— claude-opus-5-5 via GhostCLI · entrada 5834 / saída 5867 tokens
