<!-- modelo: claude-opus-5-5 -->
## 1) O que o código faz de verdade
É um **pipeline de medição/empacotamento em torno do llama.cpp**, não um quantizador próprio. Cinco subcomandos:

- `prepare()`: `convert_hf_to_gguf.py --outtype bf16` → `bf16.gguf`; gera `calib.txt` a partir de `compiler_arch.TextMix`; roda `llama-imatrix` → `imatrix.gguf`; depois `llama-quantize --pure` para **cada tipo do menu** (`pure_<t>.gguf`) e os `STOCK` mixes; exporta WikiText-2 test + `mix_eval`; grava `manifest.json` com o commit pinado.
- `measure()`: para cada tipo, dequantiza cada tensor (`gguf.GGUFReader`/`dequantize`), desfaz a permutação rotary (`unpermute()`), faz `copy_()` do tensor no parâmetro HF original e mede **KL incremental** contra o modelo sem quantização.
- `build()`: converte um plano JSON em `llama-quantize` com `--tensor-type ^nome$=tipo` por tensor, e **verifica** o arquivo saída.
- `evaluate()`: `llama-perplexity` (PPL + KLD).
- `inspect()`: arquitectura, nº de tensors, bytes.
## 2) Algoritmos, calibração, formato, qualidade
- **Quantização**: só os tipos nativos do llama.cpp (`Q2_K, IQ3_XXS, Q3_K, IQ4_XS, Q4_K, Q5_K, Q6_K, Q8_0, BF16`); bits por tensor = `8.0 * t.n_bytes` (real, não estimado).
- **Calibração**: imatrix sobre a *calibration split* do TextMix (64 janelas de 512 tokens).
- **Alocação por peça**: **não está aqui** — `measure` só produz registros (`item, option, bits, weights, dkl`); quem decide é `compiler.py allocate` (arquivo ausente).
- **Qualidade**: KL forward média `Σ p_ref·(log p_ref − log p)/N` sobre janelas *holdout*, **menos um ruído-base** (`floor = kl()` sem quantizar nada) — bom truque. Bits = custo exato.
- **Formato**: apenas GGUF; `--default Q4_K` como fallback.
- **Velocidade**: nenhuma otimização; cada swap dispara forward completo sem KV cache.

## 3) CPU vs GPU

- `llama-imatrix`, `llama-quantize`, `llama-perplexity` usam `-ngl 999`: **pedem CUDA** (o doc diz que roda em imagem modal com llama.cpp+CUDA).
- `measure` carrega o **HF inteiro em `cuda` em float32** e faz ~tensors × 4 lotes de forward: é a etapa inviável localmente.
- `GGUFReader`/`dequantize` (numpy) e parsing são CPU.

## 4) Números concretos
64 janelas × 512 calib; 8 janelas × 512 eval (seed=2); `--windows` default 16; lote 4; `-c 512 --chunks 64`; 9 tipos do menu vs 7 stock; bits = 8×bytes; `/tmp/kld` para logits-base.
## 5) Zylos

**Copiar**: (a) imatrix como sinal de sensibilidade barato; (b) protocolo *swap-único + holdout KL com ruído-base* — mede dano marginal real por peça; (c) `bits = 8·bytes` como orçamento exato; (d) **build-then-verify** (detectar fallback silencioso); (e) manifest com commit + artefactos `.gguf.broken` em vez de apagar; (f) duplo critério PPL+KLD com cache do base-KLD.

**Não serve**: não há treinamento — tudo é `no_grad`/`requires_grad_(False)`, logo **não "melhora" o modelo**, só escolhe tipos; o menu fixo impede alocação custom (4,5 bits, escalas próprias); KL só em 512 tokens sem geração/tarefas; custo O(tensors×forward) impossível num 35B com 6 GB VRAM; e **zero** código de escalonamento SSD/RAM/GPU — o problema do seu alvo fica inteiro fora daqui.

— claude-opus-5-5 via GhostCLI · entrada 5891 / saída 2876 tokens
