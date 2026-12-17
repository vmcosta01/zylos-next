<!-- modelo: claude-fable-5.2 -->
## 1) Técnicas concretas que aparecem (com números da fonte)

**PTI — `bigattichouse/packed-twin-inference` (12★):** drafts *grátis* de duas fontes arbitradas — lookup n-gram (até 31 tokens) + cabeça MTP do próprio modelo (1 layer, ~3,5 ms vs 52,6 ms de um pass; ~85% de acerto quando o lookup não ajuda). Verificação em batch "packed": checar 32 tokens custa **6,93× um token** (16 tokens = 4,5×), pois a leitura de ~25 GB de pesos é compartilhada. Em Qwen3.6-27B num MI50 32 GB: code edits 19,3 → **39,9 tok/s (2,07×)**; prose nova 1,24×; saída estruturada 1,37×. Rollback de estado híbrido-SSM: **0,02 ms**. Saída byte-idêntica, testada com `--sabotage`.

**`prashanth058/mlx-spec`:** MTP nativo + *vocab slicing*. Em Qwen3.5-4B-4bit (M3 Pro, 18 GB, ExtractBench N=27, greedy): 39,7 → **153,6 tok/s**, 1,00 → **6,99 tok/step**, decode **3,80×**, E2E 2,38× (P90 50,43 s → 12,66 s), F1 58,4% → 58,3%, `|ΔF1|=0,05%`, 20/27 bit-a-bit idênticos. Slicing do `lm_head` de 248.320 → 16.384 tokens: **4,47 → 1,73 ms/tok**. Por que K=7: latência de verify salta T=1 21,5 ms, T=8 27,8 ms, T=16 43,1 ms, T=32 77,1 ms. N-gram fallback: 1,41–1,63× com **0 MB extra de RAM**.

**`0xClandestine/mirror-sd` (62★):** DFlash block-diffusion + ANE em Rust/CoreML W8A16: 3,55× em Qwen3-8B; **85 tok/s** em Qwen3.5-27B-4bit no M4 Max, α=17,9, draft 57→36 ms, 90% de overlap.
**`joelvarun/suffixspec`:** index multi-ordem (4,3,2) com recência + draft dimensionado por confiança/EWMA → **-49,9% de tokens de verificação desperdiçados (1,94 → 0,97/token)**, retendo 90,6% do speedup (3,81× vs 4,21×); accept ratio 0,34 → 0,46.
**`tugrapaydiner/dart`:** planner que escolhe draft por custo estimado `Ĉ(a)/(1+ΣPr(L≥j))`; v0.4 **-14,05%/-12,51%** de latência warm vs v0.3, vencendo em 15/16 comparações (1,90 tok/chamada vs 1,79 do v0.3).

**`amagi-draftbench`:** harness que mede tok/s, aceitação, tokens/joule e **pico de VRAM** e recomenda um draft por orçamento de VRAM (llama-server ou vLLM).

## 2) O que funciona de verdade / o que falhou

Funciona: a invariante de equivalência (PTI, suffixspec, mlx-spec) — e o fallback "specular errado ≈ velocidade plain", que é o que dá segurança num PC fraco.
Falhou/limita: `haoxian930/qwen3-inference-experiments` obteve tempo menor **mas com divergência de tokens** — speedup sem igualdade não vale nada. mlx-spec é **greedy-only** e declara MoE **35B-A3B "not wired yet"** (nosso alvo exato). DART em 2 threads ficou 4–4 e 5,54% mais lento. Em Apple Silicon, `K=32` deu **0,61×** (pior). No mirror-sd, ANE em fp16 com QK-norm global produziu cosine ~0,5 e α=2.12.

## 3) O que o zylos deve copiar/combinar

1. **Piso grátis primeiro:** n-gram multi-ordem com backoff + comprimento de draft por confiança (suffixspec), com K ≤ ~15 (mlx-spec). Zero RAM extra, funciona em qualquer modelo — é a base do "rascunho".
2. **Teto opcional:** se o Qwen4-35B-A3B trouxer cabeça MTP, usar o **byte-range loader** do mlx-spec (~230 MB só dos tensors `mtp.*`, ~125 MB em RAM quantizado a 8-bit) em vez de carregar shards.
3. **Arbitragem lookup/MTP + gate de confiança** (PTI): lookup é o teto em código/JSON, MTP é o piso em prosa — exatamente o sinal que o **roteador** deve usar para decidir *quando* especular.
4. **Vocab slicing 16k por request** — crítico nos nossos 6 GB de VRAM + RAM compartilhada, porque corta o `lm_head` e a tabela de embeddings, não só o draft.5. **K pequeno (T≈8)**: acima disso a latência de verify sobe em escada (27,8 → 43,1 → 77,1 ms).6. **Rollback barato:** snapshot 1-copy por camada + replay só dos `n+1` aceitos (mlx-spec); é a peça que também serve ao "decompilador".7. **Instrumentar antes de acreditar:** replicar o desenho do amagi-draftbench (target×draft×ngram medindo pico de RAM/VRAM) — nenhuma medição do material é do nosso hardware, então escolha sem sweep é achismo.
8. **Planner por custo/tok do DART** encaixa direto no roteador.
Para o "decompilador": o material não trata de descompilação. A ponte útil é a suíte de equivalência do PTI (`--sabotage`): reescrever/abrir o arquivo só pode mudar *velocidade*, nunca os tokens.

## 4) Hype ou que não serve no nosso PC

- **ANE/M4 Max (85 tok/s), M3 Pro (153,6 tok/s), MI50, A100, RTX 3090**: números intransferíveis; i5-13420H + RTX 3050 6 GB não tem bandwidth nem VRAM para isso.
- **`samridhsri/hunch`**: só visualizador didático, zero ganho real; os α (~85% código, ~90% JSON, ~35% prosa) servem de intuição, não de benchmark.
- **DART medido em Supra-50M FP32 em CPU**: escala irrelevante para 3B ativos.
- **K=32, árvores grandes, 256K de contexto, `--max-num-seqs 4`** (fragmento das flags): KV disso não cabe em 23,7 GB de RAM + 6 GB.
- **Tokens/joule** (amagi): métrica de datacenter, irrelevante aqui.
- Promessas genéricas de "2–3× e 100% idêntico" sem medição local são marketing até o sweep provar.

— claude-fable-5.2 via GhostCLI · entrada 13368 / saída 5564 tokens
