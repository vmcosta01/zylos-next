<!-- modelo: claude-opus-5-5 -->
## 1) Técnicas e ideias concretas (com os números que o material traz)

- **SakanaAI/evolutionary-model-merge** (1442★, arXiv 2403.13187): fusão por otimização evolutiva de receitas de merge. MGSM‑JA: 9.6 (shisa‑gamma‑7b‑v1) e 18.4 (WizardMath) → **52.0** (EvoLLM‑JP‑v1‑7B) e 52.4 (EvoLLM‑JP‑A‑v1‑7B); lm‑eval‑harness (jp‑stable): 66.1 → **70.5**. EvoVLM‑JP: JA‑VLM‑Bench 41.10 → **51.25** ROUGE‑L.
- **tommasoMncttn/mergenetic** (109★, ACL 2025 Demo): merge como problema black‑box; busca **em espaço de parâmetros, não em espaço de gradiente**, com a promessa explícita de "no model must fit in memory twice"; usa mergekit + pymoo + lm‑eval‑harness; suporta linear soup, SLERP, TIES/DARE, task arithmetic.
- **Slashda/sub-1m-chess-llm**: RFT cumulativo com relabelagem por Stockfish, LR 8e‑6, com `L_legal` e `L_kl`; depois **weight souping 75/25** (stage10_v4_soup × stage5_rft_v4/round4) a LR 5e‑6. Resultado: P(L1–L3) **0.073 → 0.102 (+40%)**, head‑to‑head 0.520 contra o base.
- **nfsprogramming/Sable-7B**: QLoRA NF4 + "Model Soup" em Qwen2.5‑Coder‑7B (7.61B) e um `smoke_test.yaml` com *layer streaming* para **medir headroom de VRAM numa RTX 4050 6GB** — mesma classe de placa que a nossa 3050 6GB.
- **instax-dutta/soup-vs-unsloth** (2× T4 15,360 MiB, 31 GB RAM, 4 vCPU): qualidade **empatada** (held‑out 1.0373 vs 1.0405), pico de VRAM 7,111 MiB (unsloth) vs 14,867 MiB (transformers) — **2.09×** de diferença.
- **Tenzyoo/turtle_soup_game**: dois agentes — API forte faz a lógica, o modelo local fino só aprende estilo de resposta.
- **Repo "Model Soup" (evolução de hipóteses)**: scorer com validação cruzada + penalização pelo número de previsões; hipótese vencedora foi "preço sobe 58,1% a cada 10 anos".
- **iblaststatic2020/neon-bench**: linter AST determinístico (5 regras, 0–5) + *execution gate* headless (0–5).
- **Amirlaevin/Onion_Soup**: inspeção de probabilidade por token, ablação por token, gráficos de surpresa/entropia via llama‑server.
## 2) O que funciona de verdade / o que falhou

- **Funciona:** merge evolutivo com avaliação por tarefa (Sakana, números acima); Soup com backend unsloth fica a 2 MiB do nativo (7,109 MiB) e "wins ergonomics" (1 YAML).
- **Falhou:** braço `transformers` do Soup deu **OOM** quando o import do unsloth foi bloqueado; `backend: transformers` é silenciosamente backado por unsloth; `train_on_responses_only: true` "silently did nothing" (só warning). No turtle_soup, o Agente 2 local está marcado ⚠️ por problema de parsing de saída. No neon‑bench, não há baseline de modelo real — só fixtures.
- **Limitações declaradas:** soup‑vs‑unsloth é 1 seed, 50 steps, T4‑only e "not enough to rank a 0.3% quality difference"; timing por passo só foi medido limpo no braço unsloth.
## 3) O que o zylos deve copiar/combinar
1. **mergenetic (esqueleto de busca) + Sakana (algoritmo e protocolo de avaliação)**: busca em espaço de parâmetros resolve nosso teto de RAM (nunca carregar o modelo duas vezes), e o protocolo de avaliação por benchmark é o que permite dizer "melhor que as existentes" de forma defensável.
2. **Sable‑7B**: rodar sempre um *smoke test* de layer streaming medindo headroom na RTX 3050 6GB antes de subir a configuração de quantização — é exatamente o fluxo que evita travar SSD+RAM+GPU.
3. **soup‑vs‑unsloth**: ter um **avaliador neutro fora do processo** (o `scripts/eval_adapter.py` deles) para medir KLD/PPL — nunca confiar no log do trainer (foi assim que os bugs silenciosos apareceram).
4. **sub‑1m‑chess**: para o roteador/decompilador, gerar → **verificar com verificador externo** (compilador/desmontador) → rejeitar → refinar com KL para não destruir o base; e souping conservador 75/25.
5. **neon‑bench**: harness determinístico + gate de execução como métrica oficial da tarefa "decompilar binário" (só pontua se compila/roda).
6. **turtle_soup**: separar responsabilidade — roteador/lógica decide, o modelo grande só executa; é o desenho que nos dá qualidade com 3B ativos.
7. **Onion_Soup**: usar surpresa/entropia e ablação por token como critério objetivo de aceite do rascunho especulativo.

## 4) Hype ou que não serve para o nosso PC

- **Nada neste material mede 35B‑A3B em 4 bits, offload SSD/RAM/GPU, tok/s ou acceptance rate de speculative decoding.** Prometer esses números a partir daqui seria inventar; precisa de mais material (partes 1 e 3) ou de medição própria.
- **soup‑vs‑unsloth é treino** (LoRA em T4), não inferência: serve como lição de engenharia de memória, não como meta de throughput. E 7.1 GiB de pico é para um 8B NF4 — não extrapolável a 56.8B.
- **Hype:** achar que merge automático já entrega qualidade sem benchmark próprio — Sakana só mostrou ganho com avaliação publicada e por tarefa (MGSM‑JA é japonês, fora do nosso alvo).
- **Ruído:** neon‑bench, Professor‑Finding, visual‑novel bot e turtle_soup não tratam de quantização/inferência (o "soup" deles é dataset/comida).

— claude-opus-5-5 via GhostCLI · entrada 13656 / saída 4708 tokens
