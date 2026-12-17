<!-- modelo: claude-fable-5.2 -->
## 1. O que o código faz de verdade

`fq.py` é **harness de medição, não quantizador completo**. Ele abre três arquivos: o Q8_0 de referência (`SRC`), um alvo aberto em `r+` que deve ser cópia byte a byte dele, e um arquivo de imatrix (`IMAT`). Para cada camada em `range(40)` e cada projeção (`gate`/`up`/`down`) lê `blk.{L}.ffn_{ty}_exps.weight`, desquantiza com `load_q8`, obtém `imp, cnt = imatrix_weights(im, name, E, C)` (importância e **contagem de roteamento por expert**), aplica `vq_tensor(W, imp, cfg, seed=L)` e escreve de volta com `encode_q8`. Com `--hot-frac`, ordena experts por `argsort(cnt)` e dá config + codebook próprios aos mais quentes. Termina com `rel_err(W, What, imp)` e resumo JSON.

## 2. Algoritmo, calibração, bits, formato, métrica, velocidade

- **Algoritmo**: VQ com codebooks de `2^k1` e `2^k2` entradas de dimensão `d`, entradas int8. O treino real dos codebooks está dentro de `vq.py` — **não visível aqui**; só se vê a interface `Cfg(d,k1,k2).bpw(C)`.
- **Bits por peça**: definidos **manualmente** (um CFG por projeção + tier hot/cold). Não há busca, otimizador nem alocação automática.
- **Formato**: Q8_0 no disco. É *fake*-quant — o payload int8 **nunca é gravado**; o arquivo não encolhe.
- **Métrica**: erro relativo ponderado por importância. **Sem KL, sem holdout, sem perplexidade.**
- **Calibração**: já pronta, importada do `IMAT`.
- **Velocidade**: `sec` é tempo **acumulado** (não por tensor); log JSONL com flush; `--layers` permite fatiar; sem retomada automática.
## 3. CPU vs GPU

Nenhum device é fixado explicitamente, mas `torch.cuda.empty_cache()` indica que `load_q8`/`vq_tensor` esperam CUDA. Pico de memória: `W` e `What` em float32 simultâneos por tensor, com `del` + `empty_cache()` ao final.

## 4. Números concretos40 camadas; `32212254720` de parâmetros de expert (= 120 × 2²⁸ — **redondo, portanto assumido, não medido**); codebook `(2^k1+2^k2)·d` bytes; per-row fp16; exemplo `d=8,k1=8,k2=8`. Importância é `(E, C)`, transmitida sobre `R`.

## 5. Zylos: copiar / não copiar

**Copiar**: o protocolo de medição (JSONL por camada, `rel_err` ponderado por importância); o tiering hot/cold por contagem de roteamento com codebooks separados (encaixa bem num MoE A3B com routing enviesado); a contabilidade exata de bpw separando códigos/scales/codebooks; `--layers` para rodar em passadas parciais.

**Não servir**: `eval()` em string de CLI, `sys.path` absoluto hardcoded (`/home/admin1/...`), 40 camadas e 32.2B hardcoded, nome de tensor fixo — tudo amarrado a um layout específico. E principalmente a **saída Q8_0**: com 23,7 GB de RAM e 6 GB de VRAM você precisa do payload real de ~4 bits, não de uma estimativa. Além disso `encode_q8` re-quantiza, contaminando a medida com round-trip Q8_0.
**Falta e precisa entrar**: KL/perplexidade em holdout e busca automática de bits por peça — erro de peso é proxy fraco de qualidade.

— claude-fable-5.2 via GhostCLI · entrada 1380 / saída 5944 tokens
