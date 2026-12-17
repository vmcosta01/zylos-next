<!-- modelo: claude-opus-5-5 -->
## (1) O que este arquivo faz de verdade

Não é código: é diário de engenharia ("nord engine roadmap"). Só aparecem nomes de módulo/símbolos, nenhuma classe: `engine/nord/dspglue.c` (flags `NORD_HVX`, `_FRAC`, `_THREADS`, `_PF`, `_CHECK`, `_PAUSE`), `engine/dsp/skel/qdsp_skel.c` (serve loop "method 5"; job op 1 = Q4S, op 2 = probe 2‑bit), `engine/dsp/host/qhost.c` (`sync`, bench `q4s`, `QOP=2`), `engine/tree2` (sweeps `T<budget>:<depth>:<width>:<topk>:<pmin>:<ngbr>:<ngK>` e `B<chain>:<pth>:<p2min>`), `scripts/gen_nothink.py`/`conv_nothink.py`, `MTP_EXTRA_SHARDS`. O que existe: MoE em telefone SD765G com chain MTP + guesser, e dois experimentos **fechados** (DSP HVX e draft trees).

## (2) Quantização, formato, qualidade

- **Q4S**: int4 com sub‑scales por bloco 32×256; DSP devolve somas int32 exatas, CPU aplica o scale f32 em NEON na mesma ordem de FMA → resultado **bit‑idêntico** (`max|cpu-hvx| = 0`). Também IQ2/IQ3/Q3R; probe 2‑bit = 2432 B / bloco 32×256 = **2,375 bpw**.
- "Alocação por peça" real = **experts por token** (6→5→4→3), densos fixos em 4‑bit.
- Formato: GGUF (`nord-v0-e192.gguf`); pack corta ~6,5 GB de experts não usados.
- Qualidade: **same‑top‑token em holdout** (21 prompts), não KL, não perplexity. **Não há calibração de quantização** (nenhum imatrix); calibração só do guesser: 5.663 respostas/2,7M tokens, val p09 2,061→2,052.

## (3) CPU vs acelerador
CPU: kernel Q4S (NEON) + epílogo f32. cDSP: só o `vrmpy` (0,89 ms em N=1). Não há GPU; o análogo (DSP) perdeu.

## (4) Números

11,88 tok/s code, 7,9 GB RAM, alvo 20 tok/s. HVX 80–110 GMAC/s vs CPU 125; teto bruto 150 GMAC/s (=1,34 ms) contra gate de 188 GMAC/s → 1,04x/0,64x, **reprovado**. Handoff DSP 1,1 µs (FastRPC 125 µs), p99 1,3, max 62 µs/20k jobs. DRAM compartilhada ~17 GB/s. IQ3/IQ2 = 6,3 tok/s. Chain MTP = 37 ms de 305 ms por step. Holdout: 89,88% / 88,88% / 87,42%.

## (5) Para o zylos

**Copiar:** (a) o protocolo de gate numérico *antes* de escrever código, incluindo o teto bruto barato; (b) medição a N=1 (interativo single‑stream); (c) paridade bit‑a‑bit entre backend rápido e fallback; (d) a tabela experts‑vs‑qualidade como sweep de top‑k; (e) prune de experts nunca roteados + mmap; (f) "correr a corrida duas vezes" antes de subir mudança.

**Não serve:** todo o HVX/Hexagon (topologia oposta: 17 GB/s unificados vs DDR5‑5200 ~83 GB/s + PCIe + NVMe); os números absolutos; a降低 da barra 88→80% (registre qualidade e velocidade separadamente); o harness de 21 prompts.

**Furação que o zylos tem que fechar:** o roadmap não tem métrica de quantização séria. Use same‑top + perplexity/KL + imatrix próprio, e meça primeiro bytes/token sobre NVMe (~3B ativos × ~0,55 B/par ≈ 1,5–1,8 GB/token → teto de ~3–6 tok/s se vier só do SSD).

— claude-opus-5-5 via GhostCLI · entrada 2745 / saída 4980 tokens
