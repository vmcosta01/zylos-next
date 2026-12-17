<!-- modelo: claude-opus-5-5 -->
## 1) O que o código faz de verdade
`model_load()` abre o GGUF, lê hparams (MoE, GDN/SSM, hyper-connection, QSA/indexer, PLE) e **repacka cada tensor** numa arena única: `arena_init()` (hugepage de 1 GiB + resto via `MADV_HUGEPAGE`), `arena_alloc()` (bump, 128 B, morre se acabar), `make_mat_at()` (reordena blocos GGUF em intercalado de 4 linhas, apto a dot-product), `make_mat_q4()/q8_0_row()` (requant no-load), `make_mat_router()/hc()`. `nvq_open()/nvq_mat()/nvq_hot_mask()` = experts lidos de arquivo mapeado, quentes em RAM, frios em flash. `dg_find()/nvd_mat()` = side-files de densos requantizados. `prof_t/prof_bytes` = 12 buckets de timing. **Não há forward aqui** — é só carga/layout.

## 2) Quantização, formato, qualidade
- Só absmax por bloco: Q4_0 `d = max/-8` (4 bits + escala fp16), Q8_0 `amax/127`. **Sem calibração de saída, sem GPTQ/AWQ, sem Hessiana.**
- Bits por peça: decisão manual via env var. O que dá automação é o **NVQ3**: diretório por (layer, gate/up/down, expert) com `{fmt, stride, off, bytes}` → larguras mistas por expert e blobs de tamanho fixo (seek barato).
- Formatos: NVQ2 (codebook 512 B + M·(2+K/64+K/4)), NVQ3 v1, Q4T/Q4S (`(K/256)*560`), Q8S (superbloco 256/64, acum. int32), Q2R/Q3R pré-intercalados.
- Qualidade: **KL em 48 posições** (router) e acurácia holdout vs top-k. Sem perplexidade em corpus, sem erro por camada.
## 3) CPU vs GPU
Nada de GPU: engine de CPU puro, pesos em RAM/mmap. Para o zylos, a fronteira que falta: GPU = densos + atenção + experts quentes; NVMe = frios.

## 4) Números
1 GiB hugepages, +64 MiB slack, alinh. 128 B; blocos GGUF 18/20/34 B, `BB=4·sb`; Q8S 1040 B/1024 pesos (≈8,1 bpw) e 272 B/256; Q4T ≈4,4 bpw; NVQ2 ≈2,2 bpw; rope 1e7, eps 1e-6; **KL 0,86 → 0,89–1,02** com router Q8 ("no faster"); **top-k 8/7/6 → 90,46/90,22/89,88%**.

## 5) O que o zylos copia / não copia
**Copiar:** (a) *tiering* quente/frio guiado por arquivo de ranking de experts medido — é literalmente seu SSD+RAM; (b) NVQ3 como formato-alvo (diretório off/stride fixo) → prefetch determinístico; (c) o **protocolo**: todo knob só entra se medir KL/holdout, e abortar se o ganho for nulo (o router é o caso didático); (d) side-file que sobrescreve tensors — permite testar requants e loops de "melhorar o modelo" sem tocar o checkpoint original; (e) layout denso-primeiro/experts-por-último + buckets de profiling.

**Não copiar:** hugetlb 1 GiB e `mlock` de tudo (Linux-only; com 23,7 GB sufoca o Windows); arena única pré-alocada sem eviction (`arena exhausted → exit(1)`); apontar direto no mmap **sem readahead** — é exatamente aí que nascem os travamentos em NVMe; a marulhada de env vars (vire config tipado em Rust); Q8S/int32 (é ganho de CPU, não de memória).

**Realidade:** 56,8 B a ~4,4 bpw ≈ 30 GB — impossível; misto 2,2/4,4 ≈ 17–20 GB, no limite. Prefetch assíncrono + cota de RAM é o trabalho central, não a quantização.

— claude-opus-5-5 via GhostCLI · entrada 9369 / saída 5610 tokens
