<!-- modelo: claude-opus-5-5 -->
## 0) Aviso importante: isto não é código
Esta parte (1/4) é **README**, não implementação. Não há nenhuma função ou classe definida aqui — só tabelas, links de Hugging Face, CLI e dois trechos de uso. O que dá para verificar é a **superfície de API**, não o algoritmo.

## 1) O que existe de verdade (API visível)
- Classes `MLXRuntime` e `CUDARuntime` (backend Apple/NVIDIA), método `stream_generate(..., reasoning_effort=...)`, parâmetro `engram_format="fp4"`.
- CLI `lamq download|run|bench|serve|generate` com flags reais: `--memory-preset`, `--router-mode stock|balanced|fast`, `--cache-mb`, `--hot-fraction`, `--head-topk`, `--global-kv fp16|k2v1|k2v1_disk`, `--cpu-cache-mb`, `--cpu-cold-compute`, `--full-table`, `--drafter rtr2`, `--vision`.
- Empacotamento: `.safetensors` + `manifest.json` (chave `ple_table_repo`), shards 8×5,12 GB, streaming por `os.pread`.
- O compilador/quantizador (o interessante) **não aparece**; só é citado `accuracy_quant.py`.
## 2) Algoritmos e medição
- **Objetivo:** divergência KL vs. professor BF16 (não perplexidade sozinha).
- **Alocação de bits:** RCO (*Rate-Constrained Optimization*) sob **orçamento exato de bytes**; RCO orçado-por-orçamento; Hessian/Fisher **por linha**; RHT bloco-128; códigos trellis/row-trellis (`rtr2`, `rtr3`), escalas por linha em FP16, `NVFP4` em baldes sensíveis.
- **Calibração:** thinking-traces ponderadas (tokens dígito ×10); pós-treino com 4.000 passos de destilação (5,4 GPU-h); QAD 160 passos zero-byte; QAT 640 micro-passos.
- **Qualidade:** KL em nats, *top-1 agreement* (10.518 tokens), PopQA/SimpleQA (300 perguntas), AIME/GPQA/LiveCodeBench, WikiText-2.

## 3) CPU vs GPU
- **CPU/IO:** leitura de experts frios e da tabela n-gram por `pread`, cache LRU 256 MB, `--cpu-cache-mb`, `--cpu-cold-compute` (expert ausente calculado na CPU).
- **GPU:** dequant, matmul, atenção, vision encoder. **Compilar/medir KL exige o professor BF16 residente** — impossível em 6 GB.

## 4) Números que interessam ao alvo
- Split `3.5+17.1 GB`: 3,50 GB residente (644 experts quentes = 2,79 GB + LRU), 19,93 GB em disco; 83,50% (stock) vs 71,99% (fast); 78–79 MB/token; **9,8–13,2 tok/s no M5 Max, 2,4–3,7 tok/s no H100**.
- `Turbo4`: 4,125 bpw, KL 0,02988 nats, 92,43% top-1, 368,9 tok/s (M5 Max) / 1.175,7 (H100).
## 5) Zylos: copiar vs. não copiar
**Copiar:** (a) o padrão **split residente + LRU + streaming** com hot-fraction e router modes — é exatamente o orçamento RAM+VRAM+SSD; (b) **orçamento de bytes exato** como problema de otimização determinístico; (c) RHT antes de quantizar; (d) manter embedding/cabeça/experts quentes em precisão maior; (e) o **protocolo de holdout barato** (KL + top-1 + 300 perguntas) — roda no seu PC.

**Não serve:** destilação/QAT para "melhorar" (precisa do professor residente, 5,4 GPU-h); a tabela n-gram de 40,96 GB; tiers de 27–297 GB; os números de H100/M5 Max (no seu i5-13420H + RTX 3050 6 GB, espere **1–5 tok/s** com prefill limitado pelo SSD); e claims sem código ("12× menos KL que Q4_K_M") — só conte se reproduzir.

— claude-opus-5-5 via GhostCLI · entrada 9585 / saída 3993 tokens
