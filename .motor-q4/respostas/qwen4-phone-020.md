<!-- modelo: claude-opus-5-5 -->
## 1) O que este código faz de verdade- Forward pass de 1..`NORD_MAXT` tokens (espelhando `qwen4exp.cpp` do llama.cpp). Blocos: kernels vetoriais (`vexp4`, `vexp_sub_sum`, `silu_rows`, `swiglu_rows`), quantização de **ativações** (`actset_init`, `quant_rows_b`, `quant_unit`), agendador de GEMM (`MMJ`, `run_mm`, `mm_unit`), buffers (`Work`, `work_init`), estado (`state_new`, `state_reset`, `spec_commit`), hyper-connections (`hc_norm_unit`, `hc_post_unit`, `hc_mix_c`, `hc_combine`) e delta net (`gdn_step`, `gdn_step4`).
- É **runtime de inferência**. Não há treino nem otimização de modelo aqui.

## 2) Quantização, calibração, formato, qualidade

- Só quantização de ativação em blocos: `ACT_Q8K` (bloco 256), `ACT_Q8B64` (64), padrão 32; `ActBuf` guarda `q/d/s` + fallback fp32 `f`.
- Peso 4-bit aparece apenas como `NF_IS_X4` (`stride*M/4`); o kernel de dequant (`mat_mul_rows`) e o formato de arquivo **não estão nesta parte**.
- **Zero** calibração, **zero** política de bits por tensor, **zero** KL/holdout/perplexity. "Velocidade" = profilaxia: `now_sec`, `prof_bytes[P_HC]`, `nord_gdn_sub[]`, `nord_uexp`, env `NORD_PROF`.
## 3) CPU vs GPU

- GPU/DSP: `run_mm` tenta `nord_gpu_start` só nos 8 primeiros jobs, senão `nord_dsp_start`; cada `MMJ.rM` define quantas linhas a CPU assume.
- Só CPU: quant de ativações, RMSNorm, sigmoid/SiLU, GDN (`gdn_step4`), conv/SSM state, KV/QSA cache, PLE. Vetorização é `#if aarch64`.

## 4) Números concretos

- exp grau 6, ~1e-7 rel.; clamp ±87/±88; tabela `EXP2F_T[32]`; "bit-identical, testado em 2^32 floats"; 5× libm.
- Blocos 256/64/32; limiar `K≥4096` com chunks 1024; `aligned_alloc(64)`.
- `rpu = 32768/bytes_por_linha` (mín. 4, múltiplo de 4); `NORD_MINU`=2; `HC_CH`=64.
- Buffers 12288/8192/4096/2048/512; QSA ~3,2 KB/token; estado GDN fp32 "60 MB"; ≤8 jobs na GPU.

## 5) Para o zylos
**Copiar (ideia/fórmula/protocolo):**
- O split dinâmico por linhas (`rM`) com `rpu ∝ 32768/bytes_row` — é exatamente o mecanismo "RAM+VRAM+SSD" que um i5-13420H/RTX 3050 6 GB precisa, já que ~20 GB a 4 bits não cabem na placa.
- `prof_bytes` por camada como orçamento de banda → base para prefetch do NVMe.
- Quantizar ativação sob demanda e re-quantizar só quando o consumidor exige outro tipo (`alt[4]`).
- `spec_commit` com estado aplicado *lazy* (evita reler/escrever 60 MB por tentativa rejeitada).
- Paridade bit-a-bit CPU/GPU e toggles por env para A/B barato.
**Não serve:**
- NEON/aarch64, `_GNU_SOURCE`/`sys/mman.h`, caminho DSP: no seu alvo precisa de AVX2+FMA (`_mm256`) e I/O Windows.
- `Work W` e `static ActSet alt[4]` globais: não reentrante, um request por vez, e pré-alocação estática de `MAXT*HE` é desperdício com 23,7 GB.
- KV/QSA em fp32 via `calloc`: estoura contexto longo; exige KV quantizado/paged.
- Nada aqui atende "quantizar e melhorar o modelo": isso deve estar em outro arquivo — peça as partes 2–4 antes de decidir.

— claude-opus-5-5 via GhostCLI · entrada 10698 / saída 4069 tokens
