<!-- modelo: claude-fable-5.2 -->
## 1) O que o código faz de verdade
- `load_q8`/`encode_q8` fazem ponte GGUF⇄torch; `rotate`/`hadamard` aplicam rotação de Hadamard por blocos no eixo de entrada (input dim 2048 gate/up, 512 down).
- `vq_tensor_` é o caminho principal; `vq_multi` gera `nc` codebooks e cada grupo escolhe um; `weighted_kmeans`+`assign` são o motor; `imatrix_weights` monta a importância; `rel_err` é a única métrica; `__main__` só varre camadas×tipos×configs e imprime JSON.
- **Não há escritor de arquivo nem kernel de dequant**: sai `W_hat` float em VRAM + número. Sem empacotamento de índices, sem attention/KV/lm_head.

## 2) Algoritmo, calibração, bits, formato, qualidade
- Escala por grupo: `quant_scales` = max fp16 por linha × código linear de `sbits` (`k=round(s/smax·L−1)`, L=2^sbits).
- Índices: k-means ponderado sobre vetores de `d` pesos, init por amostragem via CDF de importância (`searchsorted`), Lloyd com update final em dados completos, stage-2 residual opcional (`k2`).
- **Alternância-chave**: fixos os índices, escala ótima em forma fechada `s_opt=Σ(Ig·Wg·Qg)/Σ(Ig·Qg·Qg)`, depois re-quantiza a escala.
- Calibração: imatrix `in_sum2 (E,C)` + `counts (E,)`, que já embute frequência de roteamento; piso `floor=0.01` da média da camada para experts nunca roteados.
- Bits: `bpw=(k1+k2)/d+(sbits+log2 nc)/G+16/C`.
- Qualidade: **só MSE relativo ponderado. Sem KL, sem holdout, sem perplexity**. Velocidade (`sec`) sem `cuda.synchronize` e incluindo `rel_err` → inútil como benchmark.

## 3) CPU vs GPU
Pesado todo em CUDA (tf32). CPU-only: parse do GGUF/imatrix (numpy), `.cpu().numpy()`, loops, JSON. O tensor inteiro float32 `(E,R,C)` e o `Wt` materializado por `.reshape` vivem na VRAM — **não cabe em 6 GB**.

## 4) Números concretos
Default `d8k12G32s4` → 1,5+0,125+16/C ≈ **1,63 bpw** (C=2048) e 1,66 (C=512): ~2,3 bits, bem abaixo da sua meta de 4 bits. `sample=2^21`, chunk de assign `2^17`, init quantílico `2^20`, `iters=12`, `rounds=2`, `floor=0.01`, chunk de encode = 16 experts, camadas 0,13,26,39, codebook por expert 32 B (d2k4) / 256 B (d4k6).

## 5) zylos: copiar e não copiar
**Copiar:** (a) o objetivo ponderado por expert com `in_sum2` + piso para experts mortos — é a ideia valiosa; (b) amostragem por CDF de peso em vez de uniforme; (c) realimentação de codeword morta nos piores atendidos; (d) a escala ótima fechada alternada com os índices; (e) o chunking (`assign` em blocos) como disciplina de VRAM; (f) reportar bpw junto do erro.

**Não serve:** o formato (inexistente), a falta de avaliação real, o `eval()` na CLI, caminhos hardcoded e, sobretudo, o suposto "tudo na GPU". Para o seu alvo, o loop precisa ser **por expert / por bloco de linhas**, com dequant no kernel e orçamento fixo de VRAM (~2 GB), senão o PC trava. Falta também medir latência tokens/s e holdout — e portar para Rust, não torch.

— claude-fable-5.2 via GhostCLI · entrada 4892 / saída 5000 tokens
