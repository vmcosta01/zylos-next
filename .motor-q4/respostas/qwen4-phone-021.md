<!-- modelo: claude-fable-5.2 -->
## 1. O que o código fazMotor de inferência **100% CPU** (NEON/aarch64) de um modelo híbrido GDN+atenção:- `layer_linear`: quantiza ativações (`quant_rows`/`mat_act_type`), roda fusão de 2 matmuls (`MMJ j[2]` = qkvz+ba) via `run_mm`, depois conv causal, GDN e projeção de saída.
- `conv_unit`: conv1D kernel `KC=4` + SiLU, vetorizada; L2-norm de heads q/k (acumulador em `double`).
- `gdn_unit`/`gdn_step4`: recorrência delta-rule linha-a-linha do estado `S×S`, 4 linhas simultâneas (`GDN_JB=4`, env `NORD_GDN4`).- Caminho novo `NORD_GDNC=1` (padrão): `gdn_gram_unit` + `gdn_chunk_unit` resolvem a recorrência **em forma fechada** (G = produto cumulativo de g, c = produto de g_{u+1..t}, Gram KK/KQ), lendo o estado 2x/1x por passada em vez de 2x por token. Só se `Hv <= 64`.
- `rope`/`rope3`: M-RoPE intercalado (seções 11/11/10), bit-idêntico ao 1-D para texto.
- `qsa_select`/`qsa_proj_unit`/`qsa_score_unit`/`qsa_pick_unit`: atenção esparsa QSA — blocos de `qsa=4`, score `sum relu(q·k)/√D`, top-k por **quickselect**, mais a cauda incompleta; keys em fp16.
- Infra de speculative decoding: `spec`, `pend`, `conv_save`/`conv_in`, double-buffer `cur_buf ^ 1` (commit/rollback).

## 2. Quantização/calibração/formato/qualidade**Nada disso aqui.** Só há quantização *de ativação* por camada (`mat_act_type`) e `dequant_row`/`gt_row_bytes` para embeddings. Sem calibração, sem alocação de bits por tensor, sem KL, sem holdout, sem tokenizer/formato de arquivo, sem tokens/s medidos — apenas `prof_bytes[P_LIN_PROJ]` e `prof_t[P_GDN, P_LIN_PROJ, 0..2]`.
## 3. CPU vs GPU
Tudo é CPU (`pool_run` com workers). **Não há nenhum caminho GPU/CUDA/mmap/NVMe neste trecho** — a RTX 3050 fica fora dele.

## 4. Números
`GDN_JB=4`, `GT_MAX=2*NORD_MAXV`, alinhamento a múltiplos de 16, `KC=4`, `QSA_RCH=64`, `QSA_BCH=256`, `kb[512]`, `tmp[4*256]`, `gdn_heads[64]`, `Hv<=64`, `scale=1/√S`, rope 11/11/10, `eps`/`m->eps` em double.

## 5. Para o zylos
**Copiar:** (a) GDN em forma fechada por chunk — converte recorrente sequencial em GEMM pequeno, ótimo para CPU+RAM; (b) sub-chunks alinhados a 16 → **determinismo bit-a-bit** por batch/snapshot, protocolo de teste valioso; (c) fusão de matmuls e quantização só de ativações; (d) `prof_bytes` como métrica primária (é o que decide se cabe em RAM ou cai para NVMe); (e) snapshot/rollback para speculation; (f) QSA: blocos de 4 + quickselect + keys fp16 para cortar KV.
**Não serve:** intrínsecos `vdupq_n_f32`/`vfmaq_f32` e `v4f` de 16 B (virar AVX2/FMA é reescrever); `getenv` com `static int` (flags mágicas, não configuráveis); `static gdn_heads[64]` (não reentrante); `malloc/calloc` por token em `qsa_pick_unit`; o `gdnchk` copia o estado e dobra memória — ruim com 23,7 GB; e **nenhum** material para a segunda fase (quantizar/melhorar o modelo) — esse pedaço tem que vir de outro arquivo.

— claude-fable-5.2 via GhostCLI · entrada 9953 / saída 2873 tokens
