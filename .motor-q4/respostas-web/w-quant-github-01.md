<!-- modelo: claude-sonnet-5-5 -->
## 1) Técnicas concretas e números medidos

- **APEX (`localai-org/apex-quant`, 497★)** — precisão mista por *tipo de tensor* e por camada, com gradiente (bordas mais precisas, meio mais agressivo). Em Qwen3.5-35B-A3B: Quality **21,3 GB → PPL 6,527** (F16: 6,537 em 64,6 GB), KL médio 0,0114, HellaSwag 83,0%, tg128 62,3 t/s; I-Quality 21,3 GB → PPL 6,552, KL 0,0102, HS 83,5%. Bate o Unsloth UD-Q8_K_XL (45,3 GB, PPL 6,536, HS 82,5%) com metade do tamanho. Imatrix diversificado (chat/código/reasoning/tool-calling, **sem Wikipedia**). Em denso (Qwen3.8-27B): a alocação medida só vence a plana **abaixo de ~15,2 GB**; `output` é 15,3x mais sensível que `token_embd`; bordas do FFN custam 2,63x por byte.
- **Ember (`hp6590728-beep/polaris-8gb-moe`)** — Qwen3.6-35B-A3B (19 GB) numa RX 590 de 8 GB com Vulkan + offload de experts por camada: Q4_K_M com denso requantizado → **24,29 t/s decode / 121 t/s prefill, PPL +1,5%** (6,7609→6,8596); intocado → 22,50 t/s; MIX2 (experts q2_K) → 24,87 t/s com **PPL +19,5%**. KV cache q4_0, `--moe-cache-mib`, `-cmoe`, draft MTP. Upload de experts por token: 120 MiB / 77,8% de acerto (Qwen3.6) vs **27,2 MiB / 95,3% (Qwen4)**. Qwen4-35B-A3B: 15,5–16,0 t/s decode, 15,54 em 32k, prefill 159 t/s; mmproj funciona (14,5–14,6 t/s com a torre na CPU, 47 t/s de prefill de imagem na GPU).
- **MixMoE (`Isk4R1oT/mixmoe`)** — roteamento segue Zipf; 4-bit "quente" / 2-bit "frio" corta **33–38%** da memória MoE vs 4-bit uniforme (5,33x vs FP16) e PPL menor que 3-bit uniforme (1,3990 vs 1,4303).
- **GEMQ (`jndeng/GEMQ`, ICML 2026 / arXiv 2605.23078)** — ILP (HiGHS/Gurobi) de bits por expert até 1,5 bit + fine-tune do roteador; quant real ≈ fake (0,06% PPL em DeepSeek-V2-Lite, 0,03% em OLMoE).
- **Pipeline GGUF Qwen3.8-27B** — imatrix reproduzível, SHA256 do original, calibração renderizada com o chat template (modo thinking *e* não-thinking), PPL+KL vs BF16, testes funcionais (thinking on/off, tool calling, visão), passos retomáveis, mmproj.
- **Guia GGUF (`Ralpberry-Labs`)** — Q4_K_M ≈ 4,9 bpw (32B ≈ 19,6 GB); "maior a 4 bits costuma vencer menor a 8 bits"; reservar memória para o KV; `IQ4_XS` → `Q3_K_M`/`IQ3_M` quando não cabe; inspetor GGUF e calculadora sem dependências.
- **`rmstxrx/vllm-hybrid-quant`** — INT4 Marlin nos experts + FP8 nas dense: 15,0→**21,5 t/s** (+43%), ITL P50 67→46,4 ms, 68,4→64,1 GiB, KV 25,8→31,4 GiB (banda por token 20,6→11,5 GB).

## 2) O que funciona de verdade / o que falhou

Funciona: Q4_K_M como padrão comunitário (Ollama e `-hf`) e a receita "denso mais alto, experts mais baixo" medida no Ember (+1,5% PPL). Falha: experts em q2_K (+19,5% PPL → não é o baseline do Ember); "por FP8 num checkpoint GPTQ com `--quantization gptq_marlin`" → vLLM converte FP8→BF16 e **não** melhora banda (vllm-hybrid-quant); alocação medida em denso acima de ~15,2 GB (APEX). *Aviso: este bloco só contém repositórios — não há posts do r/LocalLLaMA/HN no material, logo o "na prática" são os dead-ends documentados pelos autores.*
## 3) O que o zylos deve copiar

- **Combinar APEX + Ember**: alocação por tipo/layer do APEX sobre um pipeline GGUF rigoroso (SHA256, imatrix diversificado, testes funcionais de thinking/tool-calling). Alvo: experts em IQ3/IQ4_XS, atenção/denso em Q5–Q6.
- **Medir KL médio/máximo + PPL + HellaSwag/tool-calling**, não só PPL (APEX; pipeline Qwen3.8-27B). É isso que permite *provar* ser melhor que os existentes.
- **Do Ember, o que salva nosso PC é a gestão de cache de experts** (27,2 MiB/token, 95,3% de acerto) com KV q4_0/q8 e folga para contexto: é o mecanismo que deixa SSD+RAM+GPU rodando sem travar.
- **Roteador**: GEMQ (fine-tune pós-quantização) + o critério Zipf quente/frio do MixMoE, mais `-cmoe`.
- **"Descompilador"**: GGUF é self-describing, tipado, com tipo por tensor e mmap (Ralpberry) — dá para reescrever tensors seletivamente em Rust, exatamente como `requant_dense.py` do Ember (byte-exact nos experts, requant no denso).

## 4) Hype / não serve no nosso PC

- **vllm-hybrid-quant**: medido em DGX Spark (128 GB, 273 GB/s); exige vLLM+CUDA — inviável em 6 GB de VRAM/Windows.
- **APEX medido em DGX Spark 122 GB**: os t/s não transferem; só a estratégia e os PPL/KL valem.
- **Q-Strata** ("Code coming soon"), **MoE_Compressed_Research** (checklist vazio), **vmoe-compression** (MoE de visão, ImageNet), **Dynamic-PTQ** (stack PyTorch/FlatQuant/QuaRot; MoE só Mixtral-8x7B) — nada aproveitável.
- **GEMQ/MixMoE**: ideias sim, kernels Triton/MLX não; o PPL 1,3990 do MixMoE não é verificável a partir do material.

— claude-sonnet-5-5 via GhostCLI · entrada 14765 / saída 6699 tokens
