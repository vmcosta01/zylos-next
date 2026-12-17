<!-- modelo: claude-fable-5.2 -->
## 1. O que este código faz de verdade

É a **alça de quantização por estágios**, não um round-tripper genérico:

- `layer_args` / `layer0_inputs`: pré-computam, para cada chunk de calibração, os kwargs de cada camada (masks, rotary, KV compartilhado) e a entrada do layer 0; hooks com `Stop` permitem rodar **uma camada isolada** (`run_layer`).- `quantize_stage`: com `register_forward_pre_hook` captura o X real de cada submódulo no modelo quantizado (`model`) e no de referência (`ref`) e acumula **H = XᵀX/n_tok** e **D = (X−X̃)ᵀX̃** (termo cross entre branches).
- Alvo: `cross_target` → `W* = W(I + α·solve(H + λ·mean(diag H)·I, Dᵀ)ᵀ)`, resolvido em float64; depois `best_word` → `word(...)` (motor trellis/rotação, definido em parte anterior) arredonda contra a métrica H (`E @ H * E`).
- `quantize_embedding`: emb/head/PLE ordenados por frequência de token (`TextMix`/`TemplatedMix`) ou `softmax_fisher`, com tokens especiais forçados a `inf`.
- `cross_maps`/`cross_cv`/`cross_rounded`: correção de cross-term com **CV por metades das janelas**.
- `--library`: gera a mesma matriz em 1…4 bits para busca de alocação; `row_plan`/`row_split`: grupos de linhas com bits diferentes.
- `remember_capture`: salva alvos pré-quantização (`compiler-rounding-targets-1`) em arquivo atômico (`.tmp` + `replace`).

## 2. Algoritmos, calibração, formato, métrica
- Rounding ponderado por Hessiana (estilo GPTQ) sobre códigos **trellis/lattice** de 1–4 bits + rotação Hadamard por estágio (`in-shared`).
- Calibração: forward em chunks de texto tokenizado; H normalizado por token (média 1).
- Métrica: **erro quadrático de saída fechado**, não KL nem perplexity: `drop = 2αa − α²b`, `a = Σ(WD ⊙ ΔW)`, `b = Σ(ΔW Hg ⊙ ΔW)`, α ótimo = `a/b` clipado em [0,1]. Holdout = janelas ímpares.
- Velocidade: só `time.time()` em embeddings; nada medido.## 3. CPU vs GPU

- **GPU (DEV)**: forwards, hooks, acumulação de H/D.
- **CPU**: alvos, `torch.linalg.solve/cholesky/svd_lowrank` em **float64**, `W.cpu().double()` por matriz, busca de seeds. Há switch `C.GPU_SWEEP`/`--cpu-trellis`.

## 4. Números concretos
`CV_DAMP=(1,10,100)`, `CV_RANKS=(64,256)`, `CV_ALPHAS=(0,0.25,0.5,0.75,1)`; trellis `T_tr` ou maior de `320,256,128,64` que tile as linhas; library `range(1,5)`; `n_move = len(imp)*share//64*64`; seeds `1000i+100·block_seed+j+SEED_SHIFT`, `+7919·t`; `seed0=8000` (head), `9000` (PLE).

## 5. Para o zylos

**Copiar:** protocolo de **H/D por estágio com holdout em metades e α fechado em a/b** (zero forwards extras); regressão do cross-term como correção barata; ordenação de embeddings por frequência/Fisher + especiais primeiro; alocação por grupos de linhas ordenadas por importância (runs de 64); sementes determinísticas; exportação atômica e captura de alvos — ideia directly aproveitável para o runtime do zylos.

**Não serve:** o formato é próprio (`torch.save` de dicts, `CODES`/`EXPORT`), **não GGUF/safetensors** — sem ecossistema; tudo é float64, e i5-13420H/3050 tem FP64 ~1:64 e 23,7 GB; exige o modelo original em memória (56,8 B em fp16 ≈ 114 GB). Ou seja: **ferramenta de produção num servidor**, não no PC alvo. O que migra para lá é o *algoritmo*, não o código.

— claude-fable-5.2 via GhostCLI · entrada 7166 / saída 3036 tokens
