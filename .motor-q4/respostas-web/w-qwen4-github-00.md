<!-- modelo: claude-sonnet-5-5 -->
# Parte 1 — o que o material entrega (só GitHub; não vieram r/LocalLLaMA, HN nem arXiv)

## 1) Técnicas concretas, com números e fonte
- **Expert tiering VRAM→RAM→NVMe com cache de working set** — `wiseaser/qwen4-35b-on-8gb-vram-80toks` (RTX 3060 8 GB + 32 GB DDR4, i5-12490F AVX2-sem-AVX-512, Windows, Strata 0.1.74, UD-IQ4_XS): **~70 tok/s diário, 87.1 pico, 80.5 a 100K de contexto, prefill 1483 tok/s em 15K**, pico de VRAM **6943–7003 MiB**, cache de **1675 slots**. É o perfil mais próximo do nosso (nossa GPU tem 6 GB, menos que os 8 deles).- **"Nenhum byte ocioso"** — `freriadoc/Avalon`: buffers de compute emprestados ao cache de experts entre fases, slots de prefetch do prefill emprestados, o fim do KV além do contexto usado vira cache de experts, reserva "calculada, não chutada"; CPU calcula experts faltantes enquanto a GPU calcula os em cache; PCIe prefetcha no prefill. Resultado: Qwen3.8-Flash-Next 89 GiB a **~49 t/s com 16 GB de RAM e ~88 com 32 GB**; Qwen4 a **151 t/s / 6258 t/s prefill** (7900 XT) e **120 t/s / 4031 t/s** numa RTX 4070 12 GB.
- **MTP/spec decoding** — Avalon com 2 draft tokens: **66.1 → 98.4 t/s**; wiseaser: `--spec 2` é o "sweet spot" medido, **99% de aceitação** em texto repetitivo.
- **Tail skip por rank** — Avalon: ignora experts roteados em rank ≥7; sem ele 62.8/90.7 t/s (prompt curto) e 51.2/71.0 (250k), prefill dentro de 3%; **GSM8K igual com e sem**. Default on no Qwen3.8, off no Qwen4.
- **PLE (n-gram table) é o gargalo estrutural** — `seppia` stream a tabela de 20.5B n-grams da RAM a **0.00 GiB de VRAM**; `llm.asm` usa 11 GiB de PLE; wiseaser: shard 2 carrega a **tabela PLE de 160M linhas** e **`--ple-io mmap` é obrigatório no Windows (direct I/O falha no primeiro prompt)**; `Indras-Mirror/Xolotl`: manter GGUF em NVMe e **não** setar `--ple-io`, porque Qwen4 lê linhas PLE a cada token.
- **Qualidade de quant** — Xolotl: arquivo XQ 29 GB fecha **~70% do gap restante até Q8_0**; trellis TQP4/TQP3 até **~2 bpw**; diagnóstico "**Qwen4 comprime mal: o routing está em navalha**". Swift-Qwen4 (override em runtime): **MATH 89 → 92% com 18% menos tokens**; Sparkle+Unbound LoRA: Gauntlet **5.51 vs 5.09**; heal LoRA fechou **59% do gap de KL** de um 1.6-bit experimental. Maya: quants mantêm **97.7–99.2%** da acurácia zero-shot; Maya-S acerta o mesmo próximo token **92.6%** (DeepSeek 1017).
- **KV** — wiseaser `--kv int8` + `--kv-grow`; seppia até **2-bit SealKV**; Avalon q8_0/q4_0 e 256k inteiro em **<19.7 GiB de VRAM**.

## 2) O que funciona de verdade / o que falhou

Funciona: Strata em Windows/8 GB com `--ple-io mmap`; tiering + cache de experts; MTP com janela 2; `--kv-grow` (K/V só ocupa VRAM das células atingidas); auto-tuning de hardware (Maya); avaliação por benchmark real com juiz (`nicedreamzapp/claude-code-local`: Qwen4 **94.3%** vs DaisyRose 86.7%, ~7x mais rápido).
Falhou/limitação: direct I/O no Windows; tier 800K **pior** que 512K (68.2 vs 74.0 tok/s) porque K/V pinado rouba slots de expert — "escolha o tier que você usa, não o máximo"; **87.1 tok/s é best case**, real ~70; prompt de 200K leva **219 s de prefill** antes do 1º token; XQT trellis **não roda em llama.cpp upstream**; seppia é "super early beta", CLI vai quebrar.

## 3) O que o zylos deve copiar/combinar
- **Esqueleto**: clonar o wiseaser (4 bits, experts na RAM, cache em VRAM, `--kv int8`, `--kv-grow`, `--spec 2`, `--vram-reserve-mib` baixo, `--prefill auto`). Com 6 GB de VRAM o ganho **não** virá de mais experts em VRAM, e sim de spec decoding + prefetch.
- **Scheduler**: o "tudo ocupado ao mesmo tempo" do Avalon, com kernels **AVX2** (i5-13420H não tem AVX-512 — usar a variante AVX2 citada no Xolotl, 2.3–3.4x mais rápida) e prefetch PCI-E conservador (nosso link é de laptop).- **PLE**: obstáculo nº1. Combinar seppia (streaming com 0 VRAM) + wiseaser (`mmap` no Windows) + Xolotl (arquivo em NVMe); pinar em RAM só as linhas quentes.
- **Roteador/decompilador**: usar ranking de roteamento como orçamento de bits (quentes com mais bits, frios em TQP3/TQP4), e seguir o Xolotl como modelo de "arquivo reescrevível": engine de formato próprio, override de tensor em runtime e LoRA de reparo medido por KL — a mesma camada de leitura de tensors serve para a tarefa de decompilar.
- **Prova de "melhor que todas"**: métrica do Maya (% de próximo token idêntico ao original) + protocolo de jobs reais do claude-code-local.

## 4) Hype / não serve ao nosso PC

`llm.asm` (150 tok/s, Ring-0 em NASM, 22 GB de VRAM numa 3090) é demonstração, não alvo. MTPLX **274/300 tok/s** (M5 Ultra, 128 GB), Xolotl **214–264 tok/s / 1M ctx** e DeepSeek 552B a 33–41 tok/s (4090), seppia **718–906 tok/s** exigindo **20.6 GiB de VRAM** — o fatbin `sm_86` casa com nossa Ampere, mas os números não. O banner "Anthropic has banned us" do seppia e "otimização em parceria com IA" do Avalon são retórica. **Nenhuma medição neste material cobre i5-13420H + 6 GB de VRAM**: todos esses números são teto de hardware mais forte, não promessa.

— claude-sonnet-5-5 via GhostCLI · entrada 16530 / saída 7494 tokens
