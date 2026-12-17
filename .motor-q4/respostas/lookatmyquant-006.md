<!-- modelo: claude-opus-5-5 -->
## 1) O que este código faz de verdade

- **Bloco inicial (cortado):** varre janelas de calibração, forward com `requires_grad_(True)`, `log_softmax`, amostra um token com `torch.multinomial`, retropropaga `logp * peso(window)` e guarda por módulo hook a soma do quadrado do gradiente. Depois normaliza (`w/w.mean()`), aplica `clamp(floor, ceiling)` e normaliza de novo → **sensibilidade por matriz**, fatiada por chunk. É o motor de `output_sensitivity` e `guided_weights`.
- `run_layer(L, h, ak)`: executa uma camada aceitando args posicionais ou kwargs (devolve `out[0]` se for tupla).
- `evaluate(model, ref, ids, bs)`: ppl = `exp(NLL/n_tok)` e **KL direto ref→quant** (`Σ p_ref·(log p_ref − log p_q)`). Detalhe lido no código: `n_pos += x.numel()` conta tokens de entrada, não posições previstas → denominador do KL inconsistente com o NLL.
- `main()`: ~60 flags; programas `orig|dense|plan|rtn4|gptaq5|lm6x|tr3x`; rotação `none|quarot|pinned` (RHT + canais "maciços"); carrega o modelo **inteiro** em `DEV` via HF cache e grava um JSON de resultados.

## 2) Algoritmos, formato, métricas

- Lloyd–Max "words", trellis/beam (`--trellis-rows width,look`, fit `lloyd|ema`), Hadamard randomizado multi-semente, cross-terms estilo QEP (α, ridge `LAM`), `--stream-cancel`, GSQ, fine-tune por camada (lr 3e-6; escalas de linha/coluna 3e-4), row-split por importância, `--library` grava cada matriz em 1–4 bits para busca de alocação.
- **Alocação por peça não está aqui**: vem de `compiler.py`/busca externa (planos, `--row-plan` rowgroup-plan-1).
- Formato: JSON + `--export` (runtime Apple Silicon), `--save` denso, `--save-codes`. **Sem GGUF/ggml.**
- Métricas: ppl/KL por ctx, `--eval-mix` por fonte com peso igual, `--calib-kl` para medir overfit, holdout `--ft-valid`.
## 3) CPU vs GPU

Quase tudo em GPU (`DEV`, chunks movidos para lá). `--cpu-trellis` joga a álgebra float64 do sweep na CPU (MPS não tem float64); `--gpu-ldlq` move Lloyd–Max/3 níveis para float32 na GPU. **Nada de offload, mmap ou NVMe.**

## 4) Números concretos

4 GB só de logits+gradiente de **uma** janela; calib 64×512, chunk 8; eval 64 janelas; batch = `max(1, 2048//ctx)`; T_tr 256 (Qwen3.5/Llama-2) ou 320 (SmolLM2); library 1–4 bits; tasks: hellaswag 2000, mmlu 3000, gsm8k 250; token-floor 0.1; gauge alphas 0/0.25/0.5.

## 5) Para o zylos

**Copiar:** o protocolo `evaluate` (ppl+KL vs referência, por ctx e por fonte, peso igual); a **fórmula de sensibilidade** (norma² do gradiente, normalizar, clamp) para decidir bits por projeção/experto; mix de calibração por habilidade e pesos por token com floor 0.1; holdout + `--calib-kl` contra overfit; rotação como invariante de sanidade (ppl do modelo rotacionado = ppl original); `--library` + row-split (sobe 1 bit nas linhas mais importantes, desce nas menos).

**Não copiar:** `--export` Apple/MPS, dequant MXFP4, float32 e forward de janela inteira; o `main()` de 60 flags (vire config struct); trellis+GSQ+fine-tune (horas em 6 GB).

**Falta tudo que importa para você:** 56,8 B @ ~4 bits ≈ 28–30 GB não cabe em 6 GB de VRAM. O tiering SSD/RAM/VRAM, o formato de arquivo e o runtime de inferência têm que ser escritos do zero — este repositório só fornece o **laboratório de medição e as fórmulas**, que são valiosas; a infraestrutura é irrelevante para o alvo.

— claude-opus-5-5 via GhostCLI · entrada 6933 / saída 4342 tokens
