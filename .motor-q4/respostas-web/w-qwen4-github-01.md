<!-- modelo: claude-sonnet-5-5 -->
## 1) Técnicas com números (fonte entre parênteses)

- **Cache de experts com teto + streaming do SSD.** TensorFold (`phone-preview`) roda `RadixArk/Qwen4-35B-A3B-NVFP4` (46,9 GB, 40 camadas, 256 experts/camada) com só os experts roteados entrando num cache de 1536 MB → pico **4,33 GiB**; 6,0–6,1 tok/s em respostas curtas, 4,2–5,8 tok/s sustentado, prefill 11,9 tok/s vs 6,7 tok/s com o passe de prompt inteiro desligado.
- **Tabela n-gram (20 GB) lida do NVMe sob demanda** (strata-nvfp4): custa 0,5% de um prompt de 512K e 1–3% do decode na 5090, deixando ~19 GB de RAM livre; `--ple-io ram` realoca.
- **Camadas de memória por orçamento** (strata-nvfp4): 48 GB+ = experts (18 GB) na RAM; 60 GB+ = K/V em RAM pinada; em 32 GB só os experts que a placa não segura, 10 GB livres p/ Windows, K/V na placa.
- **Fidelidade medida do pack 4-bit**: Geode q4i vs BF16 em 4.472 tokens → **KL 0,080, top-1 idêntico 93,5%** (strata-nvfp4).
- **Speculative drafting**: qwengine — 3090: 506 tok/s DFlash2 vs 177 sem spec; 4090: 644 vs 222; 5090: até 32.034 tok/s prefill, 1.618 decode, "100% lossless", load 2,1 s.
- **Um único tensor do draft head** (MichaelS1011): `output.weight` Q8_0→Q2_K (515→159 MB) leva code decode de 85,0 → 97–107 tok/s com aceitação de 81% e saída **byte-idêntica** em temp 0; quantizar a cabeça inteira piora.
- **Decode é latência** (MichaelS1011): 34 ms fixos/step; encolher draft 2,0→1,6 GB compra ~14%, dobrar batch compra 2%.
- **Perfil por tarefa**: prose aceita só 26–36% dos drafts; `n_max 2/p_min 0,4` = 51,2 vs 44,4 tok/s em prose, mas 74,4 vs 102,8 em código.
- **Cache KV é sagrado**: frase adicionada no system prompt invalida o KV do byte 0 → 48 s; o mesmo texto no fim da última mensagem: 0,6 s.
- **Expert-cache hit rate**: 104 tok/s na RTX 4070 12 GB + Xeon de 2014 (Strata) vs 46,5 no llama.cpp, com 90,9% de acerto (lifeidle/benchmarks).
- **GPU+CPU combinados**: kindi 0.9, RTX 3060 12 GB + 40 núcleos: MTP 2 tokens = 65,3 tok/s vs 47,7 plain (llama.cpp 44,8); leitura 4.096 = 1.594 vs 333. Sem placa (i5-8400): 12,64 vs 8,92.
- **Formato próprio enxuto**: PreonStar (C99/Vulkan, BC-250 16 GB) BCQ v3.0 = 94,2 tok/s decode, 143,6 com MTP; 77,1 vs 47,1 do fork llama.cpp no mesmo `tg128`.

## 2) Na prática

**Funciona:** streaming de experts + tabela n-gram do SSD (TensorFold, strata); drafting com verificação exata (qwengine, kindi); edição cirúrgica de um tensor com prova de byte-identidade (MichaelS1011). **Falha:** 2-bit puro degrada (lifeidle: ≤12 GB usa UD-IQ2_XXS, 24–104 tok/s); quantizar a cabeça inteira do draft perde aceitação e *fica mais lento*; draft longo em prose gasta banda à toa; e o setup da Strata **recusa** "6 GB de card com 32 GB" (~30 tok/s e <10 GB de RAM).
## 3) O que o zylos deve copiar/combinar

1. **Geometria TensorFold/strata**: cache de experts de ~1,5 GB, roteador por camada, n-gram do NVMe, K/V encurtado — é a única arquitetura documentada que cabe em pouca VRAM.
2. **MTP local em vez de DFlash2**: strata usa a camada MTP do pack (2–3 drafts) fora de placas 5090; DFlash2 vem de `RadixArk/Qwen4-35B-A3B-Dflash2`, que "states no licence".
3. **Truque do `output.weight` Q2_K**: gratis speed, verificável por output byte-idêntico.
4. **Dois perfis de draft** (código `n_max 5` / prose `n_max 2`) — é o "roteador de decisão" real do material; e **stabilize o system prompt** para nunca invalidar KV.
5. **Barra de qualidade a bater**: KL 0,080 / top-1 93,5% (Geode). Para o "decompilador", o precedente é a reescrita de tensor com prova (MichaelS1011) e a edição de refusal mask por camadas (13–32, s=0,625) — mas **não há material aqui sobre decompilar binários**: isso é fora do escopo desta amostra.

## 4) Hype / não serve para o PC

- 1.618 tok/s (qwengine) e 1.034,9 tok/s (claidler) são 5090 e 2×DGX Spark + 200 GbE RoCEv2.
- Linhas da Strata marcadas com `*` são **emuladas numa 5090**: "real cards of that class decode slower" — não use 123 tok/s como expectativa.
- TensorFold foi medido "on an iPhone 16 Pro Max only".
- Notas cruzadas de lifeidle/llm-quant-benchmarks: "cross-model protocol differs, só direção, não cite absoluto".
- Nota honesta: com 6 GB + 23,7 GB o PC fica **abaixo de toda classe documentada**; o alvo realista é a faixa ≤12 GB (lifeidle: 24–104 tok/s), não 300+.

— claude-sonnet-5-5 via GhostCLI · entrada 18264 / saída 7262 tokens
