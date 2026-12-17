<!-- modelo: claude-sonnet-5-5 -->
**Aviso de escopo:** nesta parte (5/5) o material só contém GitHub — não há r/LocalLLaMA, HN nem arXiv. Logo não existe depoimento de usuário aqui e não vou inventar um.

Fontes citadas: **[ZIG]** = repo Zig de quantização (`zig build -Doptimize==ReleaseFast -Dcpu=native`, `src/safetensors.zig`); **[PDL]** = PDLPorters/PDL-ML-Quantize; **[SKILL]** = actypedef/block-scaled-ptq-research; **[KRIPTA]** = Kripta-Studios/fp4-quantization-pipeline; **[GEMMERR]** = hugoomez/quantized-gemm-error.

## 1) Técnicas e números (só do material)

**[ZIG]** — setup: Ryzen 5 7600X (Zen 4), DDR5, Linux 6.18, arquivos quentes no page cache, mínimo de 3 runs, gpt-oss-20b:
- Walltime por ISA (f32/f16/bf16): SSE2 6060/100590/15800 ms; SSE4.2 6110/101380/13350; **AVX2+F16C 1870/2290/4940**; AVX-512 1540/1690/3520; znver4 1160/1430/3130.
- Kernel nvfp4→f32: 0.3946 ns/w (SSE2) → 0.0850 (AVX2+F16C) → 0.0691 (AVX-512) → 0.0494 (native). llvm-mca: 1.584/1.496/1.206/0.475 ciclos/peso em AVX2+F16C vs 2.904/3.053/2.087/1.682 em SSE4.2.
- Tabela de vazão (trecho): f16 1410/280/270 ms, 49.1 GB/s; bf16 3120/560/520, 24.6; f32 1140/240/320, 57.3.
- Escalonamento: leitura em userspace satura em **~63 GB/s com 3 threads**; depois as cópias competem pelo barramento. Cada camada é um work item, ordenadas **desc** (shard do gpt-oss tem 20 quantizadas); um tensor de 253 MiB leva 85 ms em 1 thread vs 213 ms de trabalho ideal/thread a 6 threads. `_copy_to_iter` = 16% dos ciclos a 1 thread.
- Caveat do próprio autor: `out_buf` é reusado, a saída nunca chega à DRAM; um consumidor real escreve **8 bytes por byte de entrada quantizada** e bate no limite de escrita antes do compute.
- Teste: nvfp4/mxfp4 **bit-exato** (E2M1 × 2 escalas) em f32/f16/bf16, incluindo −0.0.
- Saída `mxfp4`: "experts passam direto, tensores BF16 são quantizados".
- A seção "Kernel vs llama.cpp" está truncada → sem números disponíveis.
**[KRIPTA]** (0 stars): INT8/INT4/FP8/MXFP4/NVFP4 do zero + calibração estilo AWQ para **Qwen3**, **PPL em WikiText-2**, GEMM FP4 em tensor core Blackwell. README vazio → nenhum número verificável.**[SKILL]** (0 stars): processo, não runtime. Gates: *"fake-quantization não sustenta claim de kernel nativo; microbenchmark não sustenta claim end-to-end"*; atribuição de erro por modelo/camada/papel do tensor/canal/token/bloco/clipping/rounding/escala; separar trabalho offline vs overhead online; progressão MicroMix → ARCQuant → SharQ; gates de evidência SM100/SM120 para claims NVFP/MXFP.

**[GEMMERR]** (0 stars): erro de GEMM quantizado sob NVFP4/MXFP4/FP8 com entradas heavy-tailed; disciplina: float64, `Generator` explícito, Parquet `sweep_{sha256(config)[:12]}`, PREREGISTRATION.md, ENVIRONMENT.md + requirements.lock, ativações reais de GPT-2. Nenhum número medido no material.
**[PDL]** (0 stars): PTQ/calibração em Perl (BF16…INT4, Q4_0/Q8_0). Só lista de formatos, zero números.

## 2) O que funciona de verdade
Não há usuário citando. O único sinal de campo é o autor do [ZIG] admitindo duas falhas: (i) os GB/s valem com page cache quente e buffer reusado; (ii) threads saturam em ~3 na leitura. Todo o resto é promessa de README.
## 3) O que o zylos deve copiar
- **Passthrough de experts no ~4 bits**: replicar o caminho `mxfp4` do [ZIG], onde especialistas não são tocados e só tensores BF16/densos são quantizados. Num MoE 56,8B/3B isso poupa conversão e erro nos ~54 B de pesos dormentes — o caminho mais curto para caber em 23,7 GB RAM + 6 GB VRAM.
- **Pipeline em streaming, nunca "carregar tudo"**: parseJson single-threaded → sort desc → N workers com contador atômico → reuso de buffer ([ZIG]). Com 253 MiB/85 ms por tensor e saturação em 3 threads, limitar workers a ~3 e usar os núcleos restantes para prefetch NVMe/offload é exatamente o que evita travar.
- **Orçamento de escrita**: pelo caveat 8 bytes/byte, nunca materializar f32 em RAM; escrever direto para shard/NVMe/GPU.- **Teste bit-exato com −0.0** ([ZIG]) como âncora do "decompilador": abrir/reescrever o arquivo tem que reproduzir os bytes de referência, senão o rewrite corrompe em silêncio.
- **Métrica + atribuição**: WikiText-2 PPL e KLD vs fp16 com baseline RTN format-matched ([KRIPTA] + [SKILL]), e erro por camada/papel de tensor ([SKILL]) para decidir onde gastar bits extras (só experts ativos e extremidades).
- **Disciplina de claim** ([SKILL]): "~4 bits mais rápido" só vale com kernel nativo medido; caso contrário o ganho real é RAM/disco.

## 4) Hype / não serve para o PC
- **AVX-512**: 1540 vs 1870 ms e 0.0691 vs 0.0850 ns/w ([ZIG]) ≈ 1,2×. O ganho real é SSE4.2→AVX2+F16C (101380→2290 ms em f16, ~44×) → `-Dcpu=native`/detecção de F16C é obrigatório; fallback SSE é inaceitável.
- **NVFP4 nativo SM100/SM120/Blackwell**: gates do [SKILL] e GEMM FP4 da [KRIPTA] são evidência de hardware que este PC não valida.
- **[PDL]** e **[SKILL]** são 0-star e, no caso do [SKILL], explicitamente "not a production quantization runtime": servem de processo, não de código.- As tabelas de 49.1/24.6/57.3 GB/s vieram de desktop com page cache quente: são teto, não expectativa.
- Nada no material cobre roteador, speculative decoding ou decompilação de binários — sem base neste corpus.

— claude-sonnet-5-5 via GhostCLI · entrada 4962 / saída 6659 tokens
