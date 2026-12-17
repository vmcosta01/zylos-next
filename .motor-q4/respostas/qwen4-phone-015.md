<!-- modelo: claude-fable-5.2 -->
## (1) O que este código faz de verdade
Só um **kernel de inferência**. `nvq2_rows()` faz GEMV (1 linha de saída por vez, batch‑1) em ARM NEON; `nvq_h2f()` só converte fp16→fp32. **Não há** quantização, calibração, alocação de bits, treino nem escrita de arquivo: ele *consome* um blob já quantizado por `quant/nvq_convert.py` (ausente do trecho).## (2) Formato, bits e "qualidade"
- Blob = 512 B de codebooks (16 livros × 32 B = 16 int8 `c0` + 16 int8 `c1`) + M linhas.
- Linha: `fp16 D` | `K/64` meta | `K/4` bytes de código.- Chunk = 64 pesos = 16 bytes de código. Cada byte = 2 nibbles; cada nibble indexa o livro do nibble alto do meta e gera **dois** valores, `c0[i]` e `c1[i]`, usados em posições distantes (lo→0‑15 e 16‑31; hi→32‑47 e 48‑63). Desquantificação por LUT `vqtbl1q_s8` + `vdotq_s32`.
- Meta low nibble = ganho inteiro `s+1` ∈ 1..16 por chunk de 64.
- Acumulador **int32** por bloco de 256 pesos; a escala de ativação `xd[]` (ACT_Q8K: int8 com escala/256) entra só no fim, em float.
- Bits/peso: 8·(K/4)/K = 2,0 + 0,125 de meta ≈ **2,13 bpw**.
- **Nada** de KL, holdout, perplexity ou métrica. Velocidade: nenhuma medida; só se infere GEMV single‑thread por chamada (faixa `r0..r1`).
## (3) CPU vs GPU
**100% CPU, 100% ARM NEON.** Zero CUDA/Metal/OpenCL. `__fp16` é extensão GCC/ARM — não existe em MSVC x86.

## (4) Números concretos
512 B de books; 16 livros; stride `2 + K/64 + K/4`; 64/chunk; 256/bloco de escala; ganho 1..16; ~2,13 bpw; K=4096 → 1090 B/linha. Margem de i32: 64·127·127·16·4 ≈ 66,4 M < 2³¹ → sem overflow.

## (5) O que o zylos deve copiar / não copiar
**Copiar (ideias/protocolo):**
- Layout **linha‑maior sequencial** — ideal para streamar experts de SSD/RAM num MoE.
- "Escala fora do laço": acumulador inteiro + ganho por grupo + escala de linha no fim. Isso é o que dá velocidade.
- Books de 512 B **compartilhados por expert** (ficam em L1 e servem todas as M linhas).
- A ideia de codebook compartilhado por expert (espírito AQLM/QuIP): bom para experts redundantes.

**Não serve:**
- Intrínsecos NEON → portar para AVX2 `_mm256_dpbusd_epi32` ou AVX‑512 `vpdpbusd` no i5‑13420H.
- `__fp16` (MSVC não tem) → conversão própria fp16↔fp32.
- GEMV‑only → prefill de prompt longo precisa de GEMM.
- ~2,13 bpw sem validação de qualidade: para 35B‑A3B com 3B ativos, 2 bpw sem medir KL/degradação é arriscado; use 4 bits como baseline e trate 2 bpw como modo "expert frio".
- Dependência de ativações Q8K: numa RTX 3050 de 6 GB, manter ativações fp16 é mais simples e rápido.

**Falta exatamente o que o zylos precisa:** calibração, alocação de bits por camada e métrica (KL/holdout) — nada disso existe neste arquivo.

— claude-fable-5.2 via GhostCLI · entrada 1252 / saída 7810 tokens
