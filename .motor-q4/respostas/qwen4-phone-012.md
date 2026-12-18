<!-- modelo: claude-opus-5-5 -->
**1) O que este código faz de verdade**
Ele *não* quantiza: é o *stage 2* de recuperação de qualidade. Lê um `.nvq` (magic `NVQ2`, 120 entradas `<IIQQ` = 40 camadas × gate/up/down), reconstrói os pesos do MoE a partir de **códigos congelados** (`parse`) e treina apenas os parâmetros contínuos no módulo `TP`: os 16 codebooks (`books`), a escala de linha fp16 log‑parametrizada (`logD`) e as escalas de grupo de 4 bits (`s`) com straight‑through. Alvo: a saída do MoE da camada batendo com o professor Q8 (`load_q8`), com **rota e gates do professor fixos**. No fim, `export()` re‑quantiza (books→int8 com a escala dobrada em D, s→inteiro), `pack()` escreve um novo `.nvq` de formato idêntico e, com `--fq`, grava `encode_q8(W)` num GGUF.

**2) Algoritmos, formato, métrica, velocidade**- Perda: `||Σ g_k E_k^q(x) − Σ g_k E_k(x)||² / ||professor||²`, fp32, só na camada; nada de backprop no resto do modelo.
- "Calibração": capturas por camada `Lxx.x16` (fp16, 2048), `Lxx.ids` (int32, 8), `Lxx.w` (fp32, 8). `--student-cap` troca **só as entradas**; o alvo continua vindo do professor.
- Alocação de bits: herdada, não decidida aqui. Por linha: 2 B de D + `nch` bytes de meta (4 bits `s−1`, 4 bits id de codebook) + `K/4` B de códigos; cada byte guarda dois códigos de 4 bits que apontam para um ponto 2D de 16 entradas → ~8 bits por 2 pesos.
- Qualidade: MSE relativo em três pontos (`val_before`, `val_after_train`, `val_after_export` — este último detecta dano do re‑export). **Sem KL, sem holdout de perplexity, sem early stopping.**- Velocidade: Adam, 300 steps, bs 8192, lr 2e‑3 com multiplicadores (books ×0,5, logD ×1, s ×5), gradient checkpointing por expert (`_expert`), log JSON a cada 50 steps; não mede tokens/s.

**3) CPU vs GPU**
Tudo que pesa é CUDA (`dev`): professor, forward do MoE, treino, export. A CPU só faz I/O: memmap do `.nvq`, `np.fromfile` das capturas, `pack().cpu().numpy()`, escrita de header/diretório e GGUF. Não há fallback CPU nem offload de NVMe.

**4) Números concretos**
40 camadas, 120 tensors, 256 experts, hidden 2048, top‑8; NB=16 codebooks, 512 B de tabela; chunk de 64 colunas → `nch=K/64`, `stride=2+nch+K/4`; `s∈1..16`; `nv=16384` de validação; professor em lotes de 8192, val de 4096, export em blocos de 32 experts; `sb=max|b|/127` clamp ±127.

**5) O que o zylos copia / o que não serve**
*Copiar:* a separação "códigos fixos → afinar contínuos"; a fórmula de perda relativa por camada com rota do professor; o trio de captura x/ids/gates + processamento camada a camada com `empty_cache`; checkpointing por expert; LRs diferenciados por tipo de parâmetro; STE com clamp; e o protocolo `val_after_export` + GGUF fQ.
*Não serve:* caminhos e dimensões hardcoded (`/home/admin1/nord-llm/quant`, 256/2048/40/16); dependência de `vq.py` e de um `.nvq` pré‑existente; professor Q8 (use o original em fp16 se existir — senão você "melhora" em relação a um alvo já degradado); greedy por camada sem objetivo global nem rollback quando `v1 > v0`; bs 8192 estoura 6 GB de VRAM. E não reescreva em Rust: rode isto como sidecar Python que emite o artefato que o zylos carrega.

— claude-opus-5-5 via GhostCLI · entrada 3804 / saída 4919 tokens
