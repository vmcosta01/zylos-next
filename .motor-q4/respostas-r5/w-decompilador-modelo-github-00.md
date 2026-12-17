<!-- modelo: claude-opus-5-5 -->
## 1) Técnicas/ideias concretas (fonte: `neopunisher/model-exper`, README)
- **KV-cache como valor de propriedade ("surgery")**: o decoder foi escrito do zero em vez de `candle-transformers` *porque estes escondem o cache dentro de cada camada de atenção*. Assim o cache pode ser: apagado por slot, inserido/substituído, mascarado da atenção (`:hide /Ada/ exact`), movido de posição (`:shift`, `:ins`, `:del`, `:evict`), **snAPSHOTeado** (`:snap`/`:restore`) e **tendo tensores reescritos diretamente**. Hooks enxergam toda ativação intermediária.
- **`:rep! /otter/ penguin`** substitui e **recalcula tudo depois** do ponto editado.
- **Arquiteturas suportadas**: llama, mistral, qwen2, qwen3 (RoPE scaling do Llama 3 e q/k‑norm do Qwen3). Modelo padrão: `Qwen/Qwen3-0.6B`. Backends: CPU (default), `--features metal` e **`--features cuda`**.
- **Steering**: sliders de Big Five + 7 emoções emitem `:steer NAME resid.11 ALPHA` (bloco 11 no Qwen3‑0.6B; o README diz usar a "mesma profundidade nos outros modelos"). Mapa de persona 2D, 3D (3 PCs) ou 2D+tempo (ordem de slot como profundidade).
- **"Next tokens" em três condições**: correndo com todos os steers ligados, recomputando o contexto sem eles, e antes da última edição — probabilidades cruas, antes de temperatura/top‑p/penalidades; `:compare [STEPS] [K]` faz o mesmo no prompt.
- **Espaço canônico de chaves** (`platos_canonical`): 1174 sujeitos conhecidos, 3 primeiros componentes principais, 12 clusters por padrão; troca de chave entre modelos (`:canon swap`), modo "auto" que tenta todas as relações e guarda o melhor ajuste; `:canon picture` usa CLIP para JPEG/PNG/WebP; **modelos extras carregam no primeiro uso**.
- **Playground web** em `127.0.0.1:8077`, bind local deliberado porque o REPL lê/escreve arquivos; automação via `:every N`, `:when TEXT`, `-e`, `--script`, `--batch`.
- **Números medidos: nenhum.** O material não traz KLD, PPL, tok/s, RAM ou benchmark. Os únicos números são de estrutura: 0.6B, bloco 11, 1174, 12, 3 PCs, 7 emoções, 8077 — e o repo tem **0 stars**, push 2026‑12‑05.
## 2) O que funciona de verdade (e o que falhou)

O material coletado contém **apenas um repo**: não vieram posts do r/LocalLLaMA, threads do HN nem resumos de arXiv. Logo não há relato de usuário nem validação independente — e 0 stars reforça isso. O que o README comprova *por construção* (não por medição): o decoder próprio roda o REPL, o streaming e o playground; o mapa canônico multiplica modelos sob demanda. **Limitações explícitas que afetam o zylos**: (a) não há MoE nem variante 30B/35B‑A3B na lista de arquiteturas; (b) profundidade de steering fixa em `resid.11`; (c) `:rep!` recalcula o sufixo inteiro (custo não medido). Nada fala de 4‑bit, RAM, offload ou velocidade.
## 3) O que o zylos deve COPIAR/combinar, e por quê

1. **Decoder com cache possuído + `:snap`/`:restore`** — é o análogo literal do "abrir/reescrever o arquivo do modelo": snapshot, rollback e reescrita de tensores sem recarregar.
2. **`:rep!` (editar + recalcular sufixo)** combinado com **rascunho especulativo**: validar o rascunho reescrevendo slots, em vez de reforwardar o prompt todo.
3. **Hooks de ativação + `:lens` (logit lens) + `:steer` por camada** como implementação barata do **roteador**: um classificador sobre o residual de uma camada intermediária, exatamente onde o repo injeta direção.
4. **As três leituras dos "next tokens" + `:compare`** = o sinal de confiança que roteador e verificador precisam, com diff pronto.
5. **Lazy load ("modelos carregam no primeiro uso")** — em 23,7 GB de RAM e 6 GB de VRAM, não se pode ter MoE + draft + roteador residentes.
6. **`--batch`/`--script` e bind em 127.0.0.1** — reprodutibilidade e segurança ao expor um REPL que lê/escreve arquivos.
7. **`--features cuda`** — é a única ponte concreta com a RTX 3050; copiar a organização de features (CPU/CUDA/Metal) do repo.

## 4) Hype / o que não serve para este PC

- **Big Five, 7 emoções, "Assistant Axis", persona tour**: interp de pesquisa, sem ganho de desempenho; repo sem qualquer métrica.
- **Mapa de 1174 sujeitos + CLIP**: exige vários modelos residentes mais CLIP — inviável em 6 GB de VRAM; o próprio README admite carregar modelos sob demanda.
- **`resid.11` hardcoded no Qwen3‑0.6B**: profundidade fixa não transfere para um MoE de 56,8 B ativos ~3 B.
- **`--features metal`**: irrelevante em Windows/RTX.
- **Zero evidência sobre o que mais importa ao zylos**: nenhuma fonte deste material menciona quantização 4‑bit, MoE, offload NVMe ou "não travar".
- **"Decompile de binários"**: o material não cobre esse tema em nenhum ponto — é escopo separado e precisa de outra coleta.

— claude-opus-5-5 via GhostCLI · entrada 1799 / saída 4019 tokens
