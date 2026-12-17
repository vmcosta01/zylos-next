<!-- modelo: claude-sonnet-5-5 -->
## 1) O que o código faz de verdade

É um **conversor de layout**, não um algoritmo de quantização. O `nvq_convert.py` lê tensors `blk.{L}.ffn_{gate,up,down}_exps.weight` de um GGUF Q8_0 via `GGUFReader`, chama `load_q8()` e `encode(W, imp)` (importados de `nvq_core`/`vq`, **não presentes neste arquivo**), e escreve um *side-file* binário para o motor "nord". O peso real (k-means/Viterbi, `vq_multi`, `perm_for`) está fora daqui. O script também monta um diretório de offsets (`struct.pack('<IIQQ', R, C, off, bytes_per_expert)`) para acesso aleatório por camada/tipo.

## 2) Algoritmo, calibração, formato, métrica, velocidade
- **Formato**: magic `"NVQ2"`, `version=1`, `n_layer=40`, `n_expert=256`. Por expert: 512 B de codebooks (16 livros × 16 entradas × 2 coords int8) + M linhas de `K/4 + K/64 + 2` bytes: fp16 `D`, K/64 bytes de meta (nibble baixo = escala 4-bit, alto = id do livro), K/4 bytes de código.
- **Packing**: 1 byte armazena **dois** códigos (lo/hi) que endereçam `c0` e `c1` — daí o decode mapear para `w[64c+j]` e `w[64c+32+j]` (interleaving pensado para NEON: 4× `TBL1` + 4× `SDOT`).
- **Calibração**: via `imatrix_weights()` com tensor de importância pré-carregado (`IMAT`); o erro é medido por `rel_err(W, What, imp)` — erro **ponderado por importância**, não MSE cru.
- **Bits**: `bpw = 2 + 8/64 + 16/K` → 2.133 (gate/up, K≈2048) e 2.156 (down, K≈512).
- **Qualidade**: só `rel_err` interno; o KLD real exige `--fq`, que **reescreve os experts no GGUF com a reconstrução exata re-encodificada em Q8_0** e manda ao `llama-perplexity`.
- **Velocidade**: loga `sec` cumulativo por tensor (`rec['sec']` é desde `t0`, não por item).
## 3) CPU vs GPU
Quase tudo é CPU/Python: parsing, serialização, escrita em disco. GPU (`dev`, `torch.cuda.empty_cache()`) só é pedida dentro de `encode`/`vq_multi`/`rel_err`. O gargalo real é I/O: um blob por camada/tipo escrito do NVMe.

## 4) Números concretos

40 camadas, 256 experts, 120 blobs; 512 B de codebooks por expert (15,7 MB total, desprezível); ~2,13 bpw → side-file de ~8–9 GB para os experts (estimativa). Com 56,8 B parâmetros a 4 bits (~28 GB) não cabe em 6 GB de VRAM nem em 23,7 GB de RAM; a 2,13 bpw fica próximo do viável.

## 5) Para o zylos
**Copiar**: (a) o **side-file com diretório por camada/tipo e offset por expert** — é exatamente o que permite demand-paging de experts do NVMe, já que só ~3 B ativos/token; (b) o protocolo `--fq` (reconstrução exata injetada no tensor original → KLD com llama-perplexity) como teste de regressão para "melhorar" o modelo; (c) erro ponderado por imatriz; (d) log JSON por camada (permite parar em camadas e comparar).
**Não servir**: caminhos hardcoded (`/home/admin1/...`, `sys.path.insert`), `n_layer=40`/`256` gravados no header mesmo com `--layers` parcial (header mente), `file_GB = (f.tell() if False else None)` (sempre `None`), `bits/n` excluindo codebooks, e ausência de treino de codebooks aqui — para o zylos isso precisa ser reimplementado em Rust com codebook training próprio, não copiado.

— claude-sonnet-5-5 via GhostCLI · entrada 2056 / saída 3059 tokens
