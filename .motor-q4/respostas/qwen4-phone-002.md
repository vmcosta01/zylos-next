<!-- modelo: claude-opus-5-5 -->
## 1. O que o código faz de verdade

Não é biblioteca, é **runbook + ferramentas C/Python** ao redor do llama.cpp b12973. O `llama-quantize` só faz o esqueleto; o valor está em: `nvq_convert.py`/`nvq_core.py` (formato NVQ2), `s3/train_kd.py` + `s3/nvq_model.py` (destilação), `tools/prune_experts.py`, `tools/gextract` (recorta tensors em gguf paralelo), `tools/dquant` (Q4S/Q4T/Q8S), `tools/nvqrank`, `tools/requant.c`, `mtp_extract.py`. Resultado: 10 arquivos (30.363 GB) + motor `nord.r9`.
## 2. Quantização, calibração, bits, formato, métrica

- **Bits por peça:** manual, por regex de nome (`ffn

⚠️ resposta CORTADA no teto de max_tokens; aumente max_tokens se precisar do resto.

— claude-opus-5-5 via GhostCLI · entrada 9329 / saída 3000 tokens
