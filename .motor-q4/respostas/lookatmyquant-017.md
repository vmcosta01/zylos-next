<!-- modelo: claude-fable-5.2 -->
## 1) O que o código faz de verdadeÉ **só o exportador** — o último milhao, não o quantizador. `Exporter.matrix()` recebe um "net" (grafo com `cores["W"]`, `cores["W.S"]`, `domain.levels`) já com códigos prontos e serializa. `Exporter.write()` varre `model.named_parameters()`, joga tudo fora do `self.coded` em bf16, salva `model.safetensors` + `lamq.json`, copia tokenizer/config. `table_bucket()` faz o mesmo para embeddings por buckets de frequência. A lógica de código real está em `opgraph.codes`/`nested` e em `compiler_artifact`.## 2) Algoritmos, bits, formato, métrica
- **Famílias:** `fp` (fica denso), `lm` (`N.lloyd_max(bits)` — tabela **nested**, serve vários widths com uma tabela) e `tr` (trellis-coded quantization: símbolos de `k` bits num caminho válido do estado 0).
- **Composição:** `W ≈ R_outᵀ·diag(S)·L[Q]·R_in`, com RHT (Hadamard aleatório) dos dois lados ou só da entrada.
- **Calibração/KL/holdout/perplexity: NENHUM.** Nada aqui decide bits por camada nem mede qualidade.
- **Formato:** `.codes` (uint32 view int32), `.scales` fp16 (1 por linha), `.s_in/.s_out` int8, `.b<k>.rows/.dense` (bf16), `trellis.k<k>` fp32; manifest JSON.
- **Velocidade:** não medida.

## 3) CPU vs GPU
`signs()`, `pack()`, `codes_of()`, `hadamard()`, `save_file()` — 100% CPU/numpy. GPU só se `core.data` já vive nela; e `float64` na 3050 é 1:64 — inviável.

## 4) Números concretos
Runs de **32** códigos → palavras de 32 bits; pad à múltiplo de 32; trellis `L=12` → **2^12 = 4096** estados; `assert err < 1e-6` em float64; escala fp16; signs int8; denso bf16.

## 5) Para o zylos**Copiar:**
1. **O auto-check:** reconstruir a matriz dos peças gravadas e exigir erro < 1e-6. É a melhor ideia do arquivo — vira teste de regressão de cada quantizador que você escrever em Rust.
2. **Nested Lloyd-Max:** uma tabela única p/ todos os k ⇒ você muda orçamento por camada **em runtime** sem recalcular. Combina com MoE: dar mais bits a experts quentes.3. **TCQ** como upgrade acima do escalar no mesmo rate.
4. **RHT com signs (1 bit/elemento)** em vez de guardar matriz; escala por linha.
5. **Manifest declarativo** por tensor (bits/shape/family) para o runtime escolher kernel.
6. `_u32` para uint32 em safetensors.
**Não serve:**
- Formato mira `runtime_mlx` (Apple). Em 6 GB de VRAM, ~30 GB de pesos a 4 bits ⇒ você precisa de **streaming NVMe/RAM com prefetch e LRU por expert**, não de um arquivo plano único. Shard por camada/expert.
- `pack()` com loop Python de 32 — lento e com padding desperdiçado.
- Semente via `torch.rand` — irreprodutível em Rust; use RNG documentado.
- Ausentes: KV cache, MoE, mmap/async. Zero reuso.

— claude-fable-5.2 via GhostCLI · entrada 2964 / saída 2896 tokens
