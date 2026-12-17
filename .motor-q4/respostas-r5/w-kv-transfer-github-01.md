<!-- modelo: claude-opus-5-5 -->
# 1. Técnicas concretas no material

**Repo "toy lab" de KV transfer** (README truncado no fragmento):
- Três ingredientes: **(a) RoPE stripping/re-application** — des-rotacionar K antes de mapear e re-rotacionar depois, para usar *um* mapa independente de posição; **(b) cross-layer top-k selection** — cada camada-alvo escolhe as k camadas-fonte que melhor explicam seu cache via score de **ridge-probe R²**, em vez de só a camada de mesmo índice; **(c) mapas ridge closed-form por (layer, head)** — ajustados uma vez por mínimos quadrados sobre um corpus pequeno e aplicados para sempre, *"no gradients"*.
- Número principal: **2,7–25× mais barato que re-prefill**.
- Métricas do `evaluate.py`: R² por tensor contra o cache verdadeiro, e **top-1 agreement + KL** no decode entre cache verdadeiro vs. transferido.
- Saída típica relatada: cache transferido cai em **R² positivo**, enquanto **a cópia ingênua (nearest-layer) fica fortemente negativa**; o transferido concorda com o prefill verdadeiro **"roughly twice as often"** que a cópia ingênua, com **"orders of magnitude fewer FLOPs"**.- Setup do toy: **4 camadas fonte → 6 camadas alvo**, larguras diferentes, **head count/head_dim iguais**; defaults de **48 tokens de prompt, 40 treino / 8 teste**; flags `--top-k 1` (ablação), `--seq-len 96 --train 80`.
- Referência citada: o resultado qualitativo seria o mesmo do paper para pares **within-family como Qwen3 14B→32B**.

**Repo `tolani007/cross_model_kv_cache_transfer-nvidia-paper-implementation-with-Nikhil-Mourya`** — 0 stars, pushed 2026-09-07, **README vazio**. Descrição afirma: um modelo de **3B reusando memória de um 1,5B, cortando 94% do compute de prefill "without losing accuracy"**. Nenhum dado no repositório sustenta isso.

# 2. O que funciona na prática

**Aqui o material não responde.** Você citou r/LocalLLaMA, Hacker News e resumos de arXiv, mas o fragmento entregue é **só JSON do GitHub** — não há um único relato de usuário, nenhum número de RAM, nenhum PPL ou KLD medido em modelo real. Não vou inventar.

O que dá para afirmar com base no próprio material:
- O método **roda em laptop** (`pip install`, `run_lab.py`) — mas com **pesos aleatórios**, e o README admite: *"random-weight toy models stand in for trained LLMs, so absolute numbers here illustrate the mechanics, not the paper's benchmarks"*.- O **copy baseline falhou explicitamente** (R² fortemente negativo) — é a única "falha documentada" no material.
- O repo de 94% é **não-reproduzível**: 0 stars, sem README, sem código descrito.

# 3. O que o zylos deveria copiar ou combinar

1. **Copiar a arquitetura de 3 peças do toy lab, não o número.** Ridge closed-form + RoPE strip + top-k cross-layer é o pacote mínimo defensável. Encaixa no seu "decompilador": o mapa ridge é um **artefato barato de pré-computar offline** (mínimos quadrados, sem gradiente) e embutir como sidecar ao lado do arquivo 4-bit — abrir, ler tabela, reescrever cabeçalho. Nada disso exige GPU.
2. **Copiar as métricas, não os benchmarks.** `top-1 agreement` + `KL` entre decode com cache verdadeiro vs. transformado é *exatamente* o sinal que seu **roteador** e seu **rascunho especulativo** precisam: se o mapa tem R² positivo, o KV vira candidato a aceitar/rejeitar por KL — é o critério de aceite pronto, de graça.
3. **Combinar top-k cross-layer com o roteador.** A seleção de camadas-fonte por R² é uma decisão por camada; seu roteador pode fazer o mesmo por *prompt* (decidir quando vale transferir vs. re-prefill), já que o custo é 2,7–25× menor só no prefill.
4. **Calibração como job de CPU/RAM.** O toy usa 40–80 amostras e ~48–96 tokens; você pode ajustar os mapas no i5-13420H, em DDR5, sem tocar na RTX 3050.

# 4. Hype / o que não serve para o PC

- **"94% cut"** do repo `tolani007/...`: puro marketing — 0 stars, README vazio. Ignore.
- **"2,7–25×"** e "orders of magnitude fewer FLOPs": só valem como **time-to-first-token**. O material mede **prefill**, não decode — e decode é onde os 6 GB de VRAM e a DDR5 sofrem. Economizar prefill não aumenta tokens/s.
- **Assunção de head count/head_dim iguais + dense full attention** (limitação declarada no README): para um MoE com quantização ~4 bits e atenção não-denso, nada no material garante que o mapa linear se sustente. Trate como risco, não como ganho.
- **Material ausente que você pediu**: nada sobre RAM, offloading SSD+RAM+VRAM simultâneo, ou modelos 4-bit. Se quiser essas respostas, mande a parte 1 e os posts do r/LocalLLaMA/HN.

— claude-opus-5-5 via GhostCLI · entrada 1250 / saída 2748 tokens
