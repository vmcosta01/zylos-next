<!-- modelo: claude-sonnet-5-5 -->
**Nota:** o material enviado (parte 4/4) contém **só repositórios GitHub** — não vieram posts do r/LocalLLaMA, HN nem papers; tudo abaixo está citado de repo.
**Abrev:** [SIS]=Sisyphbaous-DT-Project/qwen4-35b-a3b-8gb-vram-512k-146toks · [BAS]=ildargiv/basalt-3060-12gb · [ODE]=OdeenChang/qwen4-local-fit · [5090]=lifeidle/qwen4-35b-a3b-5090-laptop-24gb · [Q36]=Ninnix/q36 · [FT]=Cedriceuh/freetoken-rdna3 · [FLA]=lifeidle/qwen4-flash-air-forecast · [RX]=victoralcazardev/rx7900xtx-local-llm · [FRG]=fragmento Strata/q4e.

## 1) Técnicas com número
- **K8V4** (Key INT8 + Value rotacionado Q4_0): slot KV 1.056→816 B; KV pinado de 512K 5,16→3,98 GiB (−1,18 GiB) [SIS].- **Pool de experts 100% na RAM + 1.100 hot slots em VRAM**, PCIe 13,3 GB/s para a GPU ajudar experts frios; `expert_file_reads=0`, `pswpin=0`, RAM livre mínima 1,67 GiB; pool de 7 núcleos a 37,1 GB/s (46 µs/expert) [SIS].
- **Staging em núcleos dedicados** (`STRATA_STAGER_CPUS=3,7,9,13`): espera de 64K 20–21 s → <1 s; tráfego de KV 657,42→220,85 GiB [SIS].
- **MTP/spec 2**: 43,9→56,1 tok/s (conv, 75,6% aceite), 51,9→83,6 (struct, 87,6%), 51,5→61,3 (prose); prefill 16.384 = 2.005 wall [BAS].- **DFlash2 spec 6–8**: 829,5 tok/s agregado (8 pedidos), 374,4 single-request; MTP **perde** para DFlash2 (315,8 / 527,0) [5090].
- **Orçamento real**: não-expert = 1,89–3,04 GB (1–6 bit); 82–88% é expert roteado; Engram de 20,5B fica no NVMe (`--lazy-mode auto`); KV só em 10/40 camadas (3:1 Gated DeltaNet), 10,7 KiB/tok em Q8_0, ~1,46 GB a 128K [ODE].
- **Motor dedicado vence**: Rust+Vulkan próprio = +52–87% de decode vs ROCm e load 5,5 s (~8×) [RX].
- **Paridade de qualidade**: primeiros tokens batem com llama.cpp a **KL mediano 0,0010**, respostas idênticas bit a bit em concorrência [FRG].
- **Long-context útil**: 522.913 tokens a 51,0 tok/s (+66,7%), prefill 1.208,5, 18/18 acertos; a 16K, 46,2→63,0 tok/s (+36,4%) [SIS].

## 2) O que funciona e o que falhou na prática
- **Funciona**: motor estreito e especializado (port do ds4/antirez), com SSD streaming para quem tem pouca RAM [Q36]; offload só de experts roda em 8 GB VRAM + 14 GiB RAM [ODE].
- **Funciona, mas frágil**: MTP em Windows/sm_86 [BAS]; o próprio repo declara **n=1 por teste**, uma rodada com download ativo ("under-traffic") e binários auto-compilados mais lentos que os oficiais.
- **Falhou/retratado**: a tabela antiga do [ODE] usava prompt de 163 tokens em todas as linhas e foi substituída; decode a 131K cai a 19,35–22,13 tok/s vs 36,47 a 32K — velocidade de pedido curto não vale.
- **Falhou**: Qwen4-Flash não existe; "Released 16 Nov 2026" na Runware contradiz "Coming soon" na mesma página; `Qwen4-Flash-Early` (49.9) é rótulo de leaderboard [FLA].
- **Confissão útil**: [FT] diz que, do Qwen4-35B-A3B NVFP4, só velocidade e memória estão medidas, "a qualidade das respostas, não"; no benchmark de 29 bugs, os dois quants empataram por amostra curta.

## 3) O que o zylos deve copiar/combinar
- **Base**: [BAS] — sm_86 (mesma família Ampere da nossa RTX 3050), build Windows nativo, MIT, layout de seções `.basalt` (12/15).
- **Escala**: o [SIS] cobre 4/6 GiB VRAM; nossa 6 GB + 23,7 GB RAM permite pool de experts ~14–16 GiB pinado + hot slots bem menores, mantendo a **reserva de 600+ MiB de VRAM** que ele preserva.
- **K8V4** [SIS]: os 1,18 GiB economizados são exatamente onde apertamos.
- **"4 bits melhor"**: Q4_K_M do unsloth (experts 20,70 GB) [ODE] não fecha com Windows aberto. Caminho: backbone não-expert inteiro em VRAM (2,41–3,41 GB), experts em Q3/IQ3 e Engram só no NVMe; medir `expert_file_reads` como KPI de honestidade.
- **Roteador**: copiar a promoção por hit (`STRATA_ADAPT_FETCH=2`) [SIS] — o roteador pode ser o próprio histórico de hits, sem modelo extra; cuidado: eles mediram com 7 núcleos alimentando experts + 4 de staging, número que nosso i5-13420H não tem.
- **Rascunho**: MTP (spec 2) [BAS] + shortlist de vocabulário `--q4x --size 40960 --prior 24000` [RX] + janelas de 8 tokens com retry in-place sob pressão de VRAM [SIS].
- **Decompilador**: seguir o método do [ODE] (parsear headers GGUF reais e gerar `-ot` byte-exato) e a honestidade do conversor do [BAS]. Aceite: KL 0,0010 vs llama.cpp, determinismo bit a bit [FRG], RULER 80/80 e needles 20/20 [RX].

## 4) Hype / fora do nosso PC- 829,5 tok/s, 1M ctx (TTFT 117,6 s) e 24 GB de VRAM [5090]; 179–260 tok/s em 7900 XTX [RX]; BC-250/P100 [Q36][FRG].
- Benchmarks auto-reportados (35B-A3B vence Flash-Next em 6/12) — [FLA] avisa que **não** convertem em tok/s local.
- ROCm e Vulkan Windows: [Q36] não tem Windows como alvo; ROCm é 7900 XTX [FT].
- NVFP4/EXL3 e esperas por Qwen4-Flash [FLA]: sem caminho aqui.

— claude-sonnet-5-5 via GhostCLI · entrada 18157 / saída 10270 tokens
